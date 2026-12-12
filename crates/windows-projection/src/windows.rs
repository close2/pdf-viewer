//! The `ProjFS` calls, each behind a safe function or answered inside a callback (ADR 5477).
//!
//! **Every `Prj*` function is resolved at run time** from the system's own `ProjectedFSLib.dll`.
//! The library exists only where the optional feature `Client-ProjFS` is turned on, and a program
//! that imported it would fail to start everywhere else with the loader's dialog and no sentence
//! of ours — before `quorra`'s own refusal could be printed. Resolved here, its absence is
//! [`ProjectionError::Unavailable`], which says what to turn on.

use std::collections::HashMap;
use std::ffi::c_void;
use std::os::windows::ffi::OsStrExt as _;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock, PoisonError};

use windows::Win32::Foundation::{
    E_INVALIDARG, E_OUTOFMEMORY, ERROR_ACCESS_DENIED, ERROR_DIR_NOT_EMPTY, ERROR_FILE_NOT_FOUND,
    ERROR_IO_DEVICE, ERROR_PATH_NOT_FOUND, S_OK,
};
use windows::Win32::Storage::ProjectedFileSystem::{
    PRJ_CALLBACK_DATA, PRJ_CALLBACKS, PRJ_CB_DATA_FLAG_ENUM_RESTART_SCAN,
    PRJ_CB_DATA_FLAG_ENUM_RETURN_SINGLE_ENTRY, PRJ_DIR_ENTRY_BUFFER_HANDLE, PRJ_FILE_BASIC_INFO,
    PRJ_FLAG_NONE, PRJ_NAMESPACE_VIRTUALIZATION_CONTEXT, PRJ_NOTIFICATION,
    PRJ_NOTIFICATION_FILE_HANDLE_CLOSED_FILE_MODIFIED, PRJ_NOTIFICATION_FILE_PRE_CONVERT_TO_FULL,
    PRJ_NOTIFICATION_MAPPING, PRJ_NOTIFICATION_NEW_FILE_CREATED, PRJ_NOTIFICATION_PARAMETERS,
    PRJ_NOTIFICATION_PRE_DELETE, PRJ_NOTIFICATION_PRE_RENAME, PRJ_NOTIFICATION_PRE_SET_HARDLINK,
    PRJ_NOTIFY_FILE_HANDLE_CLOSED_FILE_MODIFIED, PRJ_NOTIFY_FILE_PRE_CONVERT_TO_FULL,
    PRJ_NOTIFY_NEW_FILE_CREATED, PRJ_NOTIFY_PRE_DELETE, PRJ_NOTIFY_PRE_RENAME,
    PRJ_NOTIFY_PRE_SET_HARDLINK, PRJ_PLACEHOLDER_INFO, PRJ_PLACEHOLDER_VERSION_INFO,
    PRJ_STARTVIRTUALIZING_OPTIONS, PRJ_UPDATE_ALLOW_DIRTY_DATA, PRJ_UPDATE_ALLOW_DIRTY_METADATA,
    PRJ_UPDATE_ALLOW_READ_ONLY, PRJ_UPDATE_ALLOW_TOMBSTONE, PRJ_UPDATE_FAILURE_CAUSE_DIRTY_DATA,
    PRJ_UPDATE_FAILURE_CAUSES, PRJ_UPDATE_TYPES,
};
use windows::Win32::System::LibraryLoader::{
    GetProcAddress, LOAD_LIBRARY_SEARCH_SYSTEM32, LoadLibraryExW,
};
use windows::core::{GUID, HRESULT, PCWSTR, s, w};

use crate::{Entry, Listing, Operation, ProjectionError, Provider, Refusal, Unwritten};

/// `FILE_ATTRIBUTE_DIRECTORY`, which a directory's basic information carries beside its flag.
const DIRECTORY: u32 = 0x10;

/// The characters that make a search expression a pattern rather than a name: `*` and `?`, and
/// the three the file system reads as DOS wildcards (`<`, `>` and `"`).
const WILDCARDS: [u16; 5] = [0x2A, 0x3F, 0x3C, 0x3E, 0x22];

/// The most one write of a file's bytes hands Windows: a multiple of every sector size, so each
/// write but the last starts and ends on the device's alignment, as `PrjWriteFileData` requires.
const CHUNK: u32 = 1 << 20;

/// The signatures `projectedfslib.h` declares, as the `windows` crate states them.
type Start = unsafe extern "system" fn(
    PCWSTR,
    *const PRJ_CALLBACKS,
    *const c_void,
    *const PRJ_STARTVIRTUALIZING_OPTIONS,
    *mut PRJ_NAMESPACE_VIRTUALIZATION_CONTEXT,
) -> HRESULT;
type Stop = unsafe extern "system" fn(PRJ_NAMESPACE_VIRTUALIZATION_CONTEXT);
type Mark = unsafe extern "system" fn(
    PCWSTR,
    PCWSTR,
    *const PRJ_PLACEHOLDER_VERSION_INFO,
    *const GUID,
) -> HRESULT;
type Fill = unsafe extern "system" fn(
    PCWSTR,
    *const PRJ_FILE_BASIC_INFO,
    PRJ_DIR_ENTRY_BUFFER_HANDLE,
) -> HRESULT;
type Place = unsafe extern "system" fn(
    PRJ_NAMESPACE_VIRTUALIZATION_CONTEXT,
    PCWSTR,
    *const PRJ_PLACEHOLDER_INFO,
    u32,
) -> HRESULT;
type WriteData = unsafe extern "system" fn(
    PRJ_NAMESPACE_VIRTUALIZATION_CONTEXT,
    *const GUID,
    *const c_void,
    u64,
    u32,
) -> HRESULT;
type Allocate =
    unsafe extern "system" fn(PRJ_NAMESPACE_VIRTUALIZATION_CONTEXT, usize) -> *mut c_void;
type Free = unsafe extern "system" fn(*const c_void);
type Matches = unsafe extern "system" fn(PCWSTR, PCWSTR) -> bool;
type Compare = unsafe extern "system" fn(PCWSTR, PCWSTR) -> i32;
type Delete = unsafe extern "system" fn(
    PRJ_NAMESPACE_VIRTUALIZATION_CONTEXT,
    PCWSTR,
    PRJ_UPDATE_TYPES,
    *mut PRJ_UPDATE_FAILURE_CAUSES,
) -> HRESULT;

/// The library's functions, resolved once.
#[derive(Debug)]
pub(crate) struct Functions {
    start: Start,
    stop: Stop,
    mark: Mark,
    fill: Fill,
    place: Place,
    write_data: WriteData,
    allocate: Allocate,
    free: Free,
    matches: Matches,
    compare: Compare,
    delete: Delete,
}

/// The functions, or [`ProjectionError::Unavailable`] where this Windows has no library.
pub(crate) fn functions() -> Result<&'static Functions, ProjectionError> {
    static FUNCTIONS: OnceLock<Option<Functions>> = OnceLock::new();
    FUNCTIONS
        .get_or_init(load)
        .as_ref()
        .ok_or(ProjectionError::Unavailable)
}

/// Loads the system's copy of the library, and never unloads it: a resolved function outlives
/// every caller.
fn load() -> Option<Functions> {
    // SAFETY: a constant name searched for in the system directory alone, so no copy planted
    // beside the program or in the working directory is loaded.
    let module =
        unsafe { LoadLibraryExW(w!("ProjectedFSLib.dll"), None, LOAD_LIBRARY_SEARCH_SYSTEM32) }
            .ok()?;
    macro_rules! resolve {
        ($name:literal, $signature:ty) => {{
            // SAFETY: `module` is loaded and stays loaded; the name is a constant.
            let address = unsafe { GetProcAddress(module, s!($name)) }?;
            // SAFETY: `$signature` is the declaration `projectedfslib.h` gives `$name`, as the
            // `windows` crate's own binding of it states, so the pointer is called as what it is.
            unsafe {
                std::mem::transmute::<unsafe extern "system" fn() -> isize, $signature>(address)
            }
        }};
    }
    Some(Functions {
        start: resolve!("PrjStartVirtualizing", Start),
        stop: resolve!("PrjStopVirtualizing", Stop),
        mark: resolve!("PrjMarkDirectoryAsPlaceholder", Mark),
        fill: resolve!("PrjFillDirEntryBuffer", Fill),
        place: resolve!("PrjWritePlaceholderInfo", Place),
        write_data: resolve!("PrjWriteFileData", WriteData),
        allocate: resolve!("PrjAllocateAlignedBuffer", Allocate),
        free: resolve!("PrjFreeAlignedBuffer", Free),
        matches: resolve!("PrjFileNameMatch", Matches),
        compare: resolve!("PrjFileNameCompare", Compare),
        delete: resolve!("PrjDeleteFile", Delete),
    })
}

/// `text`, terminated, as Windows' wide strings are.
fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

/// How the file system orders two names, which is the order a directory's entries must be
/// handed back in.
pub(crate) fn compare(functions: &Functions, first: &str, second: &str) -> std::cmp::Ordering {
    let (first, second) = (wide(first), wide(second));
    // SAFETY: both are terminated wide strings alive across the call.
    let order = unsafe { (functions.compare)(PCWSTR(first.as_ptr()), PCWSTR(second.as_ptr())) };
    order.cmp(&0)
}

/// One listing in progress: Windows asks for a directory's entries over several calls, each
/// filling a buffer until it is full.
#[derive(Debug)]
struct Session {
    /// The directory, as the projection names it.
    path: String,
    /// In the file system's order; asked of the provider once the search expression is known.
    entries: Option<Vec<Entry>>,
    /// The first entry not yet handed over.
    next: usize,
    /// The search expression, terminated, fixed by the first call or by a restart.
    pattern: Option<Vec<u16>>,
}

/// What every callback reaches through the instance context.
struct Inner {
    functions: &'static Functions,
    provider: Arc<dyn Provider>,
    sessions: Mutex<HashMap<u128, Session>>,
    /// The projection's directory, under which a written file's bytes are read.
    root: PathBuf,
}

/// A projection that is running.
pub(crate) struct Running {
    functions: &'static Functions,
    context: PRJ_NAMESPACE_VIRTUALIZATION_CONTEXT,
    /// Read by Windows' threads through the instance context until `PrjStopVirtualizing`
    /// returns, which [`Drop`] calls before this field is dropped.
    _inner: Box<Inner>,
    /// Kept beside the instance for the projection's life, though Windows copies it at start.
    _callbacks: Box<PRJ_CALLBACKS>,
}

// SAFETY: the context is an opaque handle the library's functions accept from any thread, and
// `Inner` is `Send` and `Sync` in all but the raw handle it does not hold.
unsafe impl Send for Running {}
// SAFETY: as above; `forget` is the only method, and `PrjDeleteFile` is callable concurrently.
unsafe impl Sync for Running {}

impl std::fmt::Debug for Running {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("Running").finish_non_exhaustive()
    }
}

/// The `HRESULT` a refusal is reported as.
fn refused(refusal: Refusal) -> HRESULT {
    match refusal {
        Refusal::NotFound => ERROR_FILE_NOT_FOUND.to_hresult(),
        Refusal::Denied => ERROR_ACCESS_DENIED.to_hresult(),
        Refusal::Failed => ERROR_IO_DEVICE.to_hresult(),
    }
}

/// A failed call, with Windows' words for it.
fn call_failed(call: &'static str, result: HRESULT) -> ProjectionError {
    ProjectionError::Call {
        call,
        code: result.0.cast_unsigned(),
        message: result.message(),
    }
}

impl Running {
    /// Creates `root`, marks it a virtualization root of its own and starts answering it.
    pub(crate) fn start(root: &Path, provider: Arc<dyn Provider>) -> Result<Self, ProjectionError> {
        let functions = functions()?;
        std::fs::create_dir(root).map_err(|error| ProjectionError::Root {
            root: root.display().to_string(),
            error,
        })?;
        let mut name: Vec<u16> = root.as_os_str().encode_wide().collect();
        name.push(0);
        let instance = GUID::new().map_err(|error| call_failed("UuidCreate", error.code()))?;
        // SAFETY: a terminated path alive across the call; no target, no version, and an
        // identity that outlives it.
        let marked = unsafe {
            (functions.mark)(
                PCWSTR(name.as_ptr()),
                PCWSTR::null(),
                std::ptr::null(),
                &raw const instance,
            )
        };
        // The `HRESULT` is the whole of the error `ok` builds, and `call_failed` carries it.
        marked
            .ok()
            .map_err(|_| call_failed("PrjMarkDirectoryAsPlaceholder", marked))?;

        let inner = Box::new(Inner {
            functions,
            provider,
            sessions: Mutex::new(HashMap::new()),
            root: root.to_path_buf(),
        });
        let callbacks = Box::new(PRJ_CALLBACKS {
            StartDirectoryEnumerationCallback: Some(start_enumeration),
            EndDirectoryEnumerationCallback: Some(end_enumeration),
            GetDirectoryEnumerationCallback: Some(enumerate),
            GetPlaceholderInfoCallback: Some(placeholder),
            GetFileDataCallback: Some(file_data),
            QueryFileNameCallback: None,
            NotificationCallback: Some(notification),
            CancelCommandCallback: None,
        });
        // Every operation a provider is asked to allow, for the whole tree: the four Windows asks
        // before it acts, a new file, which it reports as it is created, and a file closed after
        // a write, which is where a copy's bytes are whole.
        let mut mapping = PRJ_NOTIFICATION_MAPPING {
            NotificationBitMask: PRJ_NOTIFY_PRE_DELETE
                | PRJ_NOTIFY_PRE_RENAME
                | PRJ_NOTIFY_PRE_SET_HARDLINK
                | PRJ_NOTIFY_FILE_PRE_CONVERT_TO_FULL
                | PRJ_NOTIFY_NEW_FILE_CREATED
                | PRJ_NOTIFY_FILE_HANDLE_CLOSED_FILE_MODIFIED,
            NotificationRoot: w!(""),
        };
        let options = PRJ_STARTVIRTUALIZING_OPTIONS {
            Flags: PRJ_FLAG_NONE,
            PoolThreadCount: 0,
            ConcurrentThreadCount: 0,
            NotificationMappings: &raw mut mapping,
            NotificationMappingsCount: 1,
        };
        let mut context = PRJ_NAMESPACE_VIRTUALIZATION_CONTEXT::default();
        // SAFETY: the root is terminated; the callbacks and the instance are boxed and live in
        // the returned value until `PrjStopVirtualizing` has returned; the options and the
        // mapping are read during the call.
        let started = unsafe {
            (functions.start)(
                PCWSTR(name.as_ptr()),
                &raw const *callbacks,
                (&raw const *inner).cast::<c_void>(),
                &raw const options,
                &raw mut context,
            )
        };
        // As above: `call_failed` carries the `HRESULT`.
        started
            .ok()
            .map_err(|_| call_failed("PrjStartVirtualizing", started))?;
        Ok(Self {
            functions,
            context,
            _inner: inner,
            _callbacks: callbacks,
        })
    }

    /// `PrjDeleteFile`, keeping what a person wrote.
    pub(crate) fn forget(&self, path: &str) -> Result<(), ProjectionError> {
        let (result, cause) = self.delete(path, PRJ_UPDATE_TYPES(0));
        let gone = result == ERROR_FILE_NOT_FOUND.to_hresult()
            || result == ERROR_PATH_NOT_FOUND.to_hresult();
        // A file a person wrote into is no longer the provider's to forget, and is kept; so is a
        // directory holding a file a person made.
        let kept = cause.0 & PRJ_UPDATE_FAILURE_CAUSE_DIRTY_DATA.0 != 0
            || result == ERROR_DIR_NOT_EMPTY.to_hresult();
        if result.is_ok() || gone || kept {
            Ok(())
        } else {
            Err(call_failed("PrjDeleteFile", result))
        }
    }

    /// `PrjDeleteFile` of a file whose written bytes the provider has taken.
    pub(crate) fn discard(&self, path: &str) -> Result<(), ProjectionError> {
        let (result, _) = self.delete(path, PRJ_UPDATE_ALLOW_DIRTY_DATA);
        let gone = result == ERROR_FILE_NOT_FOUND.to_hresult()
            || result == ERROR_PATH_NOT_FOUND.to_hresult();
        if result.is_ok() || gone {
            Ok(())
        } else {
            Err(call_failed("PrjDeleteFile", result))
        }
    }

    /// `PrjDeleteFile` with what every forgetting allows, and `more`.
    fn delete(&self, path: &str, more: PRJ_UPDATE_TYPES) -> (HRESULT, PRJ_UPDATE_FAILURE_CAUSES) {
        delete(self.functions, self.context, path, more)
    }
}

/// `PrjDeleteFile` of `path` on `context`, with what every forgetting allows, and `more`: the
/// running projection's call, and a written file's discard from inside its close notification.
fn delete(
    functions: &Functions,
    context: PRJ_NAMESPACE_VIRTUALIZATION_CONTEXT,
    path: &str,
    more: PRJ_UPDATE_TYPES,
) -> (HRESULT, PRJ_UPDATE_FAILURE_CAUSES) {
    let name = wide(path);
    let mut cause = PRJ_UPDATE_FAILURE_CAUSES::default();
    // SAFETY: a terminated path and a cause to write, both alive across the call, on a context
    // that is running: the projection's own, or the one a callback was handed while it runs.
    let result = unsafe {
        (functions.delete)(
            context,
            PCWSTR(name.as_ptr()),
            PRJ_UPDATE_ALLOW_DIRTY_METADATA
                | PRJ_UPDATE_ALLOW_READ_ONLY
                | PRJ_UPDATE_ALLOW_TOMBSTONE
                | more,
            &raw mut cause,
        )
    };
    (result, cause)
}

impl Drop for Running {
    fn drop(&mut self) {
        // SAFETY: the context is running; the call returns once every callback has, which is
        // what lets `_inner` be dropped after it.
        unsafe { (self.functions.stop)(self.context) };
    }
}

/// The callback's data, the instance it was started with, and the path it names.
///
/// # Safety
///
/// `data` is what `ProjFS` passed a callback of a projection [`Running::start`] started, valid for
/// the callback's duration.
unsafe fn arrived<'a>(
    data: *const PRJ_CALLBACK_DATA,
) -> (&'a PRJ_CALLBACK_DATA, &'a Inner, String) {
    // SAFETY: the caller's.
    let data = unsafe { &*data };
    // SAFETY: the instance context is the `Inner` `Running::start` passed, alive until
    // `PrjStopVirtualizing` returns, which is after every callback has.
    let inner = unsafe { &*data.InstanceContext.cast::<Inner>() };
    // Lossy, because a name that is not Unicode names nothing a provider has: it arrives with
    // U+FFFD in it and is answered "not found".
    let path = if data.FilePathName.is_null() {
        String::new()
    } else {
        // SAFETY: a terminated string ProjFS owns for the callback's duration.
        String::from_utf16_lossy(unsafe { data.FilePathName.as_wide() })
    };
    (data, inner, path)
}

/// The key an enumeration's identity is filed under.
///
/// # Safety
///
/// `id` is the identity `ProjFS` passed the callback.
unsafe fn session_key(id: *const GUID) -> u128 {
    // SAFETY: the caller's.
    unsafe { (*id).to_u128() }
}

unsafe extern "system" fn start_enumeration(
    data: *const PRJ_CALLBACK_DATA,
    id: *const GUID,
) -> HRESULT {
    // SAFETY: ProjFS's callback data and enumeration identity.
    let ((_, inner, path), key) = unsafe { (arrived(data), session_key(id)) };
    // The provider is asked at the first fill, where the search expression says whether this is
    // a listing or a lookup of one name: `FindFirstFile` of an exact name arrives as an
    // enumeration too.
    inner
        .sessions
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .insert(
            key,
            Session {
                path,
                entries: None,
                next: 0,
                pattern: None,
            },
        );
    S_OK
}

unsafe extern "system" fn end_enumeration(
    data: *const PRJ_CALLBACK_DATA,
    id: *const GUID,
) -> HRESULT {
    // SAFETY: ProjFS's callback data and enumeration identity.
    let ((_, inner, _), key) = unsafe { (arrived(data), session_key(id)) };
    inner
        .sessions
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .remove(&key);
    S_OK
}

unsafe extern "system" fn enumerate(
    data: *const PRJ_CALLBACK_DATA,
    id: *const GUID,
    search: PCWSTR,
    buffer: PRJ_DIR_ENTRY_BUFFER_HANDLE,
) -> HRESULT {
    // SAFETY: ProjFS's callback data and enumeration identity.
    let ((data, inner, _), key) = unsafe { (arrived(data), session_key(id)) };
    let mut sessions = inner
        .sessions
        .lock()
        .unwrap_or_else(PoisonError::into_inner);
    let Some(session) = sessions.get_mut(&key) else {
        return E_INVALIDARG;
    };
    let restart = data.Flags.0 & PRJ_CB_DATA_FLAG_ENUM_RESTART_SCAN.0 != 0;
    if restart {
        session.next = 0;
    }
    if restart || session.pattern.is_none() {
        // An absent or empty expression is `*`, which is how `projectedfslib.h` says to read it.
        // SAFETY: a terminated string ProjFS owns for the callback's duration, where not null.
        let given = (!search.is_null()).then(|| unsafe { search.as_wide() }.to_vec());
        let mut pattern = given
            .filter(|given| !given.is_empty())
            .unwrap_or_else(|| vec![u16::from(b'*')]);
        pattern.push(0);
        session.pattern = Some(pattern);
    }
    let pattern = session.pattern.clone().unwrap_or_default();
    if restart || session.entries.is_none() {
        let listing = if pattern.iter().any(|unit| WILDCARDS.contains(unit)) {
            Listing::Whole
        } else {
            Listing::OneName
        };
        match inner.provider.list(&session.path, listing) {
            Ok(mut entries) => {
                entries
                    .sort_by(|first, second| compare(inner.functions, &first.name, &second.name));
                session.entries = Some(entries);
            }
            Err(refusal) => return refused(refusal),
        }
    }
    let entries = session.entries.as_deref().unwrap_or_default();
    let mut added = 0_u32;
    while let Some(entry) = entries.get(session.next) {
        let name = wide(&entry.name);
        // SAFETY: both terminated, alive across the call.
        let matched =
            unsafe { (inner.functions.matches)(PCWSTR(name.as_ptr()), PCWSTR(pattern.as_ptr())) };
        if matched {
            let info = basic(entry);
            // SAFETY: a terminated name and information alive across the call, into the buffer
            // ProjFS passed for this one.
            let filled =
                unsafe { (inner.functions.fill)(PCWSTR(name.as_ptr()), &raw const info, buffer) };
            if filled.is_err() {
                // The buffer is full: what was added is this call's answer and the rest is the
                // next call's, unless nothing fitted, which is the error itself.
                return if added == 0 { filled } else { S_OK };
            }
            added = added.saturating_add(1);
        }
        session.next = session.next.saturating_add(1);
        if matched && data.Flags.0 & PRJ_CB_DATA_FLAG_ENUM_RETURN_SINGLE_ENTRY.0 != 0 {
            break;
        }
    }
    S_OK
}

/// What Windows is told of an entry beside its name.
fn basic(entry: &Entry) -> PRJ_FILE_BASIC_INFO {
    PRJ_FILE_BASIC_INFO {
        IsDirectory: entry.directory,
        FileSize: i64::try_from(entry.size).unwrap_or(i64::MAX),
        FileAttributes: if entry.directory { DIRECTORY } else { 0 },
        ..PRJ_FILE_BASIC_INFO::default()
    }
}

unsafe extern "system" fn placeholder(data: *const PRJ_CALLBACK_DATA) -> HRESULT {
    // SAFETY: ProjFS's callback data.
    let (data, inner, path) = unsafe { arrived(data) };
    let entry = match inner.provider.entry(&path) {
        Ok(entry) => entry,
        Err(refusal) => return refused(refusal),
    };
    // The parents as Windows already holds them, and the last name in the provider's casing,
    // which is the casing the placeholder keeps.
    let named = match path.rsplit_once('\\') {
        Some((parent, _)) => format!("{parent}\\{}", entry.name),
        None => entry.name.clone(),
    };
    let name = wide(&named);
    let info = PRJ_PLACEHOLDER_INFO {
        FileBasicInfo: basic(&entry),
        ..PRJ_PLACEHOLDER_INFO::default()
    };
    // The structure's own size: no extended attribute, security or stream data follows it.
    let size = u32::try_from(size_of::<PRJ_PLACEHOLDER_INFO>()).unwrap_or(u32::MAX);
    // SAFETY: a terminated name and information alive across the call.
    unsafe {
        (inner.functions.place)(
            data.NamespaceVirtualizationContext,
            PCWSTR(name.as_ptr()),
            &raw const info,
            size,
        )
    }
}

unsafe extern "system" fn file_data(
    data: *const PRJ_CALLBACK_DATA,
    offset: u64,
    length: u32,
) -> HRESULT {
    // SAFETY: ProjFS's callback data.
    let (data, inner, path) = unsafe { arrived(data) };
    let bytes = match inner.provider.read(&path, offset, length) {
        Ok(bytes) => bytes,
        Err(refusal) => return refused(refusal),
    };
    if u32::try_from(bytes.len()) != Ok(length) {
        return refused(Refusal::Failed);
    }
    if length == 0 {
        return S_OK;
    }
    let context = data.NamespaceVirtualizationContext;
    let size = length.min(CHUNK);
    // SAFETY: a running context; the buffer is freed below on every path.
    let buffer = unsafe { (inner.functions.allocate)(context, size as usize) };
    if buffer.is_null() {
        return E_OUTOFMEMORY;
    }
    let mut result = S_OK;
    for (index, chunk) in bytes.chunks(CHUNK as usize).enumerate() {
        let at = u64::try_from(index)
            .unwrap_or(u64::MAX)
            .saturating_mul(u64::from(CHUNK));
        // Never more than `CHUNK`, which is what `buffer` holds.
        let count = u32::try_from(chunk.len()).unwrap_or(CHUNK);
        // SAFETY: `buffer` holds `size` bytes, and no chunk is longer than `size`.
        unsafe { std::ptr::copy_nonoverlapping(chunk.as_ptr(), buffer.cast::<u8>(), chunk.len()) };
        // SAFETY: the stream ProjFS named, the aligned buffer holding `count` bytes, and an
        // offset `CHUNK`-aligned past the one it asked for.
        result = unsafe {
            (inner.functions.write_data)(
                context,
                &raw const data.DataStreamId,
                buffer,
                offset.saturating_add(at),
                count,
            )
        };
        if result.is_err() {
            break;
        }
    }
    // SAFETY: allocated above by the same library, and freed once.
    unsafe { (inner.functions.free)(buffer) };
    result
}

unsafe extern "system" fn notification(
    data: *const PRJ_CALLBACK_DATA,
    is_directory: bool,
    notification: PRJ_NOTIFICATION,
    destination: PCWSTR,
    _parameters: *mut PRJ_NOTIFICATION_PARAMETERS,
) -> HRESULT {
    // SAFETY: ProjFS's callback data.
    let (data, inner, path) = unsafe { arrived(data) };
    if notification == PRJ_NOTIFICATION_FILE_HANDLE_CLOSED_FILE_MODIFIED {
        // Reported after the close, so the answer undoes no write: the provider has said what it
        // could not take in its own words, and Windows is told the notification was received.
        // What it still decides is whether the file stays, and a discard is made here, before
        // the next question, so that nothing serves the written file in the provider's place.
        if !is_directory
            && let Err(Unwritten::Discarded(_)) =
                inner.provider.written(&path, &inner.root.join(&path))
        {
            // A discard Windows refuses leaves the file as `Kept` would have; the provider has
            // logged the refusal of the bytes, and nothing here has a log of its own to add to.
            let _ = delete(
                inner.functions,
                data.NamespaceVirtualizationContext,
                &path,
                PRJ_UPDATE_ALLOW_DIRTY_DATA,
            );
        }
        return S_OK;
    }
    let operation = match notification {
        PRJ_NOTIFICATION_PRE_DELETE => Operation::Delete,
        PRJ_NOTIFICATION_PRE_RENAME => Operation::Rename,
        PRJ_NOTIFICATION_PRE_SET_HARDLINK => Operation::HardLink,
        PRJ_NOTIFICATION_FILE_PRE_CONVERT_TO_FULL => Operation::Modify,
        PRJ_NOTIFICATION_NEW_FILE_CREATED => Operation::Create,
        _ => return S_OK,
    };
    // A rename into the projection from outside it has no source here; its destination is the
    // name in question.
    let named = if path.is_empty() && !destination.is_null() {
        // SAFETY: a terminated string ProjFS owns for the callback's duration.
        String::from_utf16_lossy(unsafe { destination.as_wide() })
    } else {
        path
    };
    match inner.provider.allow(&named, operation) {
        Ok(()) => S_OK,
        Err(refusal) => refused(refusal),
    }
}
