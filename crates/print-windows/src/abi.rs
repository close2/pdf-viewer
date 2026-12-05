//! Every Windows call this crate makes, through Microsoft's `windows` crate (ADR 4525).
//!
//! **The position**, which `tests/unsafe_position.rs` counts token by token:
//!
//! - each Windows call is made inside an `unsafe fn` of this module, and nowhere else in the crate;
//! - `unsafe_op_in_unsafe_fn` is lifted here, as `viewer-ffi`'s `abi` lifts it, because each body
//!   is *entirely* the unsafe operation — a block around nearly every line of a function marks
//!   nothing out;
//! - four safe functions — [`printers`], [`default_printer`], [`queue_defaults`] and [`spool`] —
//!   each make one `unsafe` block, whose `SAFETY` comment states what the `unsafe fn` it calls
//!   upholds; every other `unsafe fn` here is called only from an `unsafe fn`, and those four are
//!   the crate's only way in.
//!
//! **What crosses**: a printer's name, a job's name, a print ticket's markup and a package's
//! bytes, all written by this tree — never a byte of a PDF (RFC 0017 section 4.1). The package is handed
//! to the XPS object model as a stream (`CreatePackageFromStream1`), and its pages go to the
//! Print Document Package API's package writer one by one (`AddPage`), which is RFC 0017 section 3.3's
//! route: "`print-job` writes the whole package as bytes, on any system, and `print-windows` loads
//! those bytes into the object model and hands its pages to the package writer."
//!
//! **COM**: [`spool`] enters the multithreaded apartment for the job and leaves it after every
//! object of the job is released; a caller that already holds a different apartment on this thread
//! is answered with `CoInitializeEx`'s own error rather than with a job in the wrong apartment.

// See the module documentation. The lift is deliberate, narrow to this file, and the position it
// gives up is replaced by a test that reads the sources back.
#![allow(unsafe_op_in_unsafe_fn)]

use windows::Win32::Foundation::HGLOBAL;
use windows::Win32::Graphics::Gdi::{
    DEVMODEW, DM_COPIES, DM_DUPLEX, DM_OUT_BUFFER, DM_PAPERSIZE, DMDUP_HORIZONTAL, DMDUP_SIMPLEX,
    DMDUP_VERTICAL,
};
use windows::Win32::Graphics::Printing::{
    ClosePrinter, DRIVER_INFO_8W, DocumentPropertiesW, EnumPrintersW, GetDefaultPrinterW,
    GetPrinterDriverW, OpenPrinterW, PRINTER_DRIVER_XPS, PRINTER_ENUM_CONNECTIONS,
    PRINTER_ENUM_LOCAL, PRINTER_HANDLE, PRINTER_INFO_4W,
};
use windows::Win32::Storage::Xps::Printing::{
    ID_DOCUMENTPACKAGETARGET_MSXPS, ID_DOCUMENTPACKAGETARGET_OPENXPS, IPrintDocumentPackageTarget,
    IPrintDocumentPackageTargetFactory, PrintDocumentPackageTargetFactory,
};
use windows::Win32::Storage::Xps::{
    IXpsDocumentPackageTarget, IXpsOMObjectFactory1, XpsOMObjectFactory,
};
use windows::Win32::System::Com::StructuredStorage::CreateStreamOnHGlobal;
use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, CoTaskMemFree,
    CoUninitialize, IStream, STREAM_SEEK_SET,
};
use windows::core::{GUID, HSTRING, PCWSTR, PWSTR};

use crate::{Duplex, Error, Job, PackageTarget, QueueDefaults, Spooled};

/// `DocumentProperties`' `IDOK`: the `DEVMODE` was written.
const IDOK: i32 = 1;

/// The crate's error for a failed call, with the call's name.
fn failed(call: &'static str) -> impl FnOnce(windows::core::Error) -> Error {
    move |error| Error::Call {
        call,
        code: error.code().0.cast_unsigned(),
        message: error.message(),
    }
}

/// The error the calling thread's last-error value names, for a call that reports failure by a
/// `BOOL` or a status rather than an `HRESULT`.
fn last_error(call: &'static str) -> Error {
    failed(call)(windows::core::Error::from_thread())
}

/// A buffer of `bytes` bytes aligned for the pointer-holding records `winspool` writes into one.
fn aligned(bytes: u32) -> Vec<u64> {
    vec![0; usize::try_from(bytes.div_ceil(8)).unwrap_or(usize::MAX)]
}

/// [`enumerate_printers`]' safe face.
pub(crate) fn printers() -> Result<Vec<String>, Error> {
    // SAFETY: `enumerate_printers` gives `EnumPrintersW` a buffer at least as large as the size
    // its first call reported, aligned for `PRINTER_INFO_4W`, and reads back only the records the
    // second call counted, whose strings live in that same buffer.
    unsafe { enumerate_printers() }
}

/// `EnumPrintersW` at level 4, over local queues and connections.
unsafe fn enumerate_printers() -> Result<Vec<String>, Error> {
    let flags = PRINTER_ENUM_LOCAL | PRINTER_ENUM_CONNECTIONS;
    let mut needed = 0_u32;
    let mut returned = 0_u32;
    // The first call asks the size, and fails with `ERROR_INSUFFICIENT_BUFFER` by design.
    let _ = EnumPrintersW(
        flags,
        PCWSTR::null(),
        4,
        None,
        &raw mut needed,
        &raw mut returned,
    );
    if needed == 0 {
        return Ok(Vec::new());
    }
    let mut buffer = aligned(needed);
    let bytes = std::slice::from_raw_parts_mut(
        buffer.as_mut_ptr().cast::<u8>(),
        usize::try_from(needed).unwrap_or(0),
    );
    EnumPrintersW(
        flags,
        PCWSTR::null(),
        4,
        Some(bytes),
        &raw mut needed,
        &raw mut returned,
    )
    .map_err(failed("EnumPrintersW"))?;
    let records = std::slice::from_raw_parts(
        buffer.as_ptr().cast::<PRINTER_INFO_4W>(),
        usize::try_from(returned).unwrap_or(0),
    );
    records
        .iter()
        .map(|record| text(record.pPrinterName, "EnumPrintersW"))
        .collect()
}

/// A string Windows wrote, read up to its terminator.
unsafe fn text(wide: PWSTR, call: &'static str) -> Result<String, Error> {
    if wide.is_null() {
        return Ok(String::new());
    }
    wide.to_string().map_err(|_| Error::Call {
        call,
        code: 0,
        message: "a name that is not UTF-16".to_owned(),
    })
}

/// [`default_printer_name`]'s safe face.
pub(crate) fn default_printer() -> Result<Option<String>, Error> {
    // SAFETY: `default_printer_name` gives `GetDefaultPrinterW` a buffer of the length in
    // characters its first call asked for, and the call writes a terminated name into it.
    unsafe { default_printer_name() }
}

/// `GetDefaultPrinterW`; `None` where the first call reports no length, which is no default.
unsafe fn default_printer_name() -> Result<Option<String>, Error> {
    let mut needed = 0_u32;
    // The first call asks the length; with no default printer set it reports none.
    let _ = GetDefaultPrinterW(None, &raw mut needed);
    if needed == 0 {
        return Ok(None);
    }
    let mut buffer = vec![0_u16; usize::try_from(needed).unwrap_or(0)];
    if !GetDefaultPrinterW(Some(PWSTR(buffer.as_mut_ptr())), &raw mut needed).as_bool() {
        return Err(last_error("GetDefaultPrinterW"));
    }
    text(PWSTR(buffer.as_mut_ptr()), "GetDefaultPrinterW").map(Some)
}

/// [`read_queue`]'s safe face.
pub(crate) fn queue_defaults(printer: &str) -> Result<QueueDefaults, Error> {
    // SAFETY: `read_queue` closes the handle it opened on every path after the open succeeded,
    // gives `DocumentPropertiesW` and `GetPrinterDriverW` buffers of the sizes their first calls
    // reported, aligned for the records written into them, and reads those records only after the
    // second call reports success.
    unsafe { read_queue(printer) }
}

/// `OpenPrinterW`, then the queue's `DEVMODE` and its driver's attributes, then `ClosePrinter`.
unsafe fn read_queue(printer: &str) -> Result<QueueDefaults, Error> {
    let name = HSTRING::from(printer);
    let mut handle = PRINTER_HANDLE::default();
    OpenPrinterW(&name, &raw mut handle, None).map_err(failed("OpenPrinterW"))?;
    let read = read_devmode(handle, &name).map(|mut defaults| {
        defaults.xps_driver = xps_driver(handle);
        defaults
    });
    // A queue already read is not unread by a handle that will not close, so the close is
    // reported only where nothing else was.
    let closed = ClosePrinter(handle).map_err(failed("ClosePrinter"));
    let defaults = read?;
    closed?;
    Ok(defaults)
}

/// The queue's own `DEVMODE`, by `DocumentPropertiesW`'s two calls.
unsafe fn read_devmode(handle: PRINTER_HANDLE, name: &HSTRING) -> Result<QueueDefaults, Error> {
    let size = DocumentPropertiesW(None, handle, name, None, None, 0);
    let Ok(size) = u32::try_from(size) else {
        return Err(last_error("DocumentPropertiesW"));
    };
    let floor = u32::try_from(size_of::<DEVMODEW>()).unwrap_or(u32::MAX);
    let mut buffer = aligned(size.max(floor));
    let devmode = buffer.as_mut_ptr().cast::<DEVMODEW>();
    if DocumentPropertiesW(None, handle, name, Some(devmode), None, DM_OUT_BUFFER.0) != IDOK {
        return Err(last_error("DocumentPropertiesW"));
    }
    let devmode = &*devmode;
    let fields = devmode.dmFields;
    let paper = devmode.Anonymous1.Anonymous1;
    Ok(QueueDefaults {
        copies: if fields.contains(DM_COPIES) {
            u32::try_from(paper.dmCopies).ok()
        } else {
            None
        },
        duplex: if fields.contains(DM_DUPLEX) {
            match devmode.dmDuplex {
                DMDUP_SIMPLEX => Some(Duplex::Simplex),
                DMDUP_VERTICAL => Some(Duplex::FlipLongEdge),
                DMDUP_HORIZONTAL => Some(Duplex::FlipShortEdge),
                _ => None,
            }
        } else {
            None
        },
        paper: fields.contains(DM_PAPERSIZE).then_some(paper.dmPaperSize),
        xps_driver: None,
    })
}

/// Whether the queue's driver is XPS-based (`GetPrinterDriverW` level 8's
/// `PRINTER_DRIVER_XPS`); `None` where its information cannot be read.
unsafe fn xps_driver(handle: PRINTER_HANDLE) -> Option<bool> {
    let mut needed = 0_u32;
    // The first call asks the size, and fails by design.
    let _ = GetPrinterDriverW(handle, PCWSTR::null(), 8, None, &raw mut needed);
    if needed == 0 {
        return None;
    }
    let mut buffer = aligned(needed);
    let bytes = std::slice::from_raw_parts_mut(
        buffer.as_mut_ptr().cast::<u8>(),
        usize::try_from(needed).unwrap_or(0),
    );
    if !GetPrinterDriverW(handle, PCWSTR::null(), 8, Some(bytes), &raw mut needed).as_bool() {
        return None;
    }
    let driver = &*buffer.as_ptr().cast::<DRIVER_INFO_8W>();
    Some(driver.dwPrinterDriverAttributes & PRINTER_DRIVER_XPS != 0)
}

/// [`spool_in_apartment`]'s safe face.
pub(crate) fn spool(job: &Job<'_>) -> Result<Spooled, Error> {
    // SAFETY: `spool_in_apartment` leaves the apartment only when its own `CoInitializeEx`
    // succeeded, and only after `spool_package` has returned, so every COM object of the job is
    // released inside the apartment it was made in; the streams it hands Windows are filled from
    // slices that outlive the calls that read them.
    unsafe { spool_in_apartment(job) }
}

/// `CoInitializeEx` for the multithreaded apartment, the job, then `CoUninitialize`.
unsafe fn spool_in_apartment(job: &Job<'_>) -> Result<Spooled, Error> {
    CoInitializeEx(None, COINIT_MULTITHREADED)
        .ok()
        .map_err(failed("CoInitializeEx"))?;
    let spooled = spool_package(job);
    CoUninitialize();
    spooled
}

/// The job itself: the package into the object model, a print job's package writer, every page.
unsafe fn spool_package(job: &Job<'_>) -> Result<Spooled, Error> {
    let objects: IXpsOMObjectFactory1 =
        CoCreateInstance(&XpsOMObjectFactory, None, CLSCTX_INPROC_SERVER)
            .map_err(failed("CoCreateInstance(XpsOMObjectFactory)"))?;
    let package = objects
        .CreatePackageFromStream1(&stream_of(job.package)?, false)
        .map_err(failed("IXpsOMObjectFactory1::CreatePackageFromStream1"))?;
    let targets: IPrintDocumentPackageTargetFactory = CoCreateInstance(
        &PrintDocumentPackageTargetFactory,
        None,
        CLSCTX_INPROC_SERVER,
    )
    .map_err(failed(
        "CoCreateInstance(PrintDocumentPackageTargetFactory)",
    ))?;
    let target = targets
        .CreateDocumentPackageTargetForPrintJob(
            &HSTRING::from(job.printer),
            &HSTRING::from(job.name),
            None::<&IStream>,
            &stream_of(job.ticket.as_bytes())?,
        )
        .map_err(failed(
            "IPrintDocumentPackageTargetFactory::CreateDocumentPackageTargetForPrintJob",
        ))?;
    let kind = target_kind(&target)?;
    let identifier = match kind {
        PackageTarget::OpenXps => ID_DOCUMENTPACKAGETARGET_OPENXPS,
        PackageTarget::MsXps => ID_DOCUMENTPACKAGETARGET_MSXPS,
    };
    let xps: IXpsDocumentPackageTarget = target
        .GetPackageTarget(&raw const identifier)
        .map_err(failed("IPrintDocumentPackageTarget::GetPackageTarget"))?;
    let sequence = package
        .GetDocumentSequence()
        .map_err(failed("IXpsOMPackage::GetDocumentSequence"))?;
    let writer = xps
        .GetXpsOMPackageWriter(
            &sequence
                .GetPartName()
                .map_err(failed("IXpsOMDocumentSequence::GetPartName"))?,
            None,
        )
        .map_err(failed("IXpsDocumentPackageTarget::GetXpsOMPackageWriter"))?;
    let documents = sequence
        .GetDocuments()
        .map_err(failed("IXpsOMDocumentSequence::GetDocuments"))?;
    let mut pages = 0_u32;
    for at in 0..documents
        .GetCount()
        .map_err(failed("IXpsOMDocumentCollection::GetCount"))?
    {
        let document = documents
            .GetAt(at)
            .map_err(failed("IXpsOMDocumentCollection::GetAt"))?;
        writer
            .StartNewDocument(
                &document
                    .GetPartName()
                    .map_err(failed("IXpsOMDocument::GetPartName"))?,
                None,
                None,
                None,
                None,
            )
            .map_err(failed("IXpsOMPackageWriter::StartNewDocument"))?;
        let references = document
            .GetPageReferences()
            .map_err(failed("IXpsOMDocument::GetPageReferences"))?;
        for index in 0..references
            .GetCount()
            .map_err(failed("IXpsOMPageReferenceCollection::GetCount"))?
        {
            let page = references
                .GetAt(index)
                .map_err(failed("IXpsOMPageReferenceCollection::GetAt"))?
                .GetPage()
                .map_err(failed("IXpsOMPageReference::GetPage"))?;
            let size = page
                .GetPageDimensions()
                .map_err(failed("IXpsOMPage::GetPageDimensions"))?;
            writer
                .AddPage(&page, &raw const size, None, None, None, None)
                .map_err(failed("IXpsOMPackageWriter::AddPage"))?;
            pages = pages.saturating_add(1);
        }
    }
    writer
        .Close()
        .map_err(failed("IXpsOMPackageWriter::Close"))?;
    Ok(Spooled {
        pages,
        target: kind,
    })
}

/// The package format the queue takes: `OpenXPS` where it is offered, which is what `print-job`
/// writes, else Microsoft's XPS, which every Print Document Package target offers.
unsafe fn target_kind(target: &IPrintDocumentPackageTarget) -> Result<PackageTarget, Error> {
    let mut count = 0_u32;
    let mut types: *mut GUID = std::ptr::null_mut();
    target
        .GetPackageTargetTypes(&raw mut count, &raw mut types)
        .map_err(failed("IPrintDocumentPackageTarget::GetPackageTargetTypes"))?;
    let offered = if types.is_null() {
        false
    } else {
        let all = std::slice::from_raw_parts(types, usize::try_from(count).unwrap_or(0));
        let open = all.contains(&ID_DOCUMENTPACKAGETARGET_OPENXPS);
        CoTaskMemFree(Some(types.cast_const().cast()));
        open
    };
    Ok(if offered {
        PackageTarget::OpenXps
    } else {
        PackageTarget::MsXps
    })
}

/// A memory stream holding `bytes`, its seek pointer at the start, as the Print Document Package
/// API asks of a stream it is handed.
unsafe fn stream_of(bytes: &[u8]) -> Result<IStream, Error> {
    let stream =
        CreateStreamOnHGlobal(HGLOBAL::default(), true).map_err(failed("CreateStreamOnHGlobal"))?;
    // `Write` takes a 32-bit count, so a package past four gigabytes goes in pieces.
    for piece in bytes.chunks(1 << 30) {
        let length = u32::try_from(piece.len()).unwrap_or(u32::MAX);
        let mut written = 0_u32;
        stream
            .Write(piece.as_ptr().cast(), length, Some(&raw mut written))
            .ok()
            .map_err(failed("IStream::Write"))?;
        if written != length {
            return Err(Error::Call {
                call: "IStream::Write",
                code: 0,
                message: format!("{written} of {length} bytes written"),
            });
        }
    }
    stream
        .Seek(0, STREAM_SEEK_SET, None)
        .map_err(failed("IStream::Seek"))?;
    Ok(stream)
}
