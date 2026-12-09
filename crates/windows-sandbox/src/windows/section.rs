//! A section of shared memory for a stream's ring on Windows: the host makes and reads it, the
//! confined worker writes it, and neither holds a reference the other can invalidate (ADR 5390).
//!
//! `confined_transport::ring` says who may touch which slot when (ADR 3513); this module is the
//! part of the Windows half that needs `unsafe`, as `inherited_descriptors::shared_mapping` is
//! Linux's, and its soundness argument is that module's:
//!
//! - The **host** maps the section read-only ([`SharedSection`]) and copies a slot out through a
//!   raw pointer into memory it owns, never forming a `&[u8]` into memory the worker may be
//!   writing; a racing write can change only which bytes arrive.
//! - The **worker** maps it read-write ([`SharedView`]) and is handed `&mut [u8]` slots, sound
//!   because the only other view is the host's, which is read-only, and the host writes the section
//!   by no other route.
//!
//! **What stands for Linux's seals.** A section backed by the paging file has the size it was
//! created with: no call shrinks one, and growing one needs `SECTION_EXTEND_SIZE`. The worker's
//! handle is duplicated into it with `FILE_MAP_READ | FILE_MAP_WRITE` alone, so it can map the
//! section and do nothing else with it — neither grow it, nor change its security, nor pass on a
//! right it was not given. An unnamed section has no name for any other process to open it by.
//!
//! **Why a handle crosses as a number.** The worker's channel is a pipe, which carries no handle;
//! the host, which created the worker and holds its process handle, writes the handle into the
//! worker's table itself (`DuplicateHandle`), and tells the worker its value in the frame. The
//! worker checks it by mapping it: a value that names no section of at least the ring's length is
//! refused by the system, and nothing is closed.

use std::os::windows::io::{AsRawHandle as _, BorrowedHandle, FromRawHandle as _, OwnedHandle};

use windows::Win32::Foundation::{
    CloseHandle, DUPLICATE_HANDLE_OPTIONS, DuplicateHandle, HANDLE, INVALID_HANDLE_VALUE,
};
use windows::Win32::System::Memory::{
    CreateFileMappingW, FILE_MAP_READ, FILE_MAP_WRITE, MEMORY_MAPPED_VIEW_ADDRESS, MapViewOfFile,
    PAGE_READWRITE, UnmapViewOfFile,
};
use windows::Win32::System::Threading::GetCurrentProcess;
use windows::core::PCWSTR;

use super::{Error, failed, last_error, refused};

/// A view of a section, unmapped when it is dropped.
#[derive(Debug)]
struct View {
    address: MEMORY_MAPPED_VIEW_ADDRESS,
    length: usize,
}

// SAFETY: a view is an address range in this process, valid for the view's life wherever the
// thread that holds it runs; nothing about it is tied to the thread that mapped it. What may be
// done through it from a shared reference is `SharedSection::copy_out`'s copy, which reads bytes
// through a pointer and forms no reference.
unsafe impl Send for View {}
// SAFETY: as above; a `&View` lends only the copy's pointer reads, which race with nothing in this
// process because nothing in this process writes the host's read-only view.
unsafe impl Sync for View {}

impl View {
    /// Maps `length` bytes of `section` with `access`.
    fn map(
        section: HANDLE,
        access: windows::Win32::System::Memory::FILE_MAP,
        length: usize,
    ) -> Result<Self, Error> {
        // SAFETY: `section` is a handle value; a value that names no section, or one shorter than
        // `length`, is refused by the call with a null address, which is checked here. The view's
        // memory is reached only through the pointer it returns, never assumed.
        let address = unsafe { MapViewOfFile(section, access, 0, 0, length) };
        if address.Value.is_null() {
            return Err(last_error("MapViewOfFile"));
        }
        Ok(Self { address, length })
    }
}

impl Drop for View {
    fn drop(&mut self) {
        // SAFETY: the address is the one `MapViewOfFile` returned and nothing else unmaps it; every
        // slice of it borrowed the view, so none outlives this. A failure leaves the range mapped
        // until the process ends, which is no worse than leaking it.
        drop(unsafe { UnmapViewOfFile(self.address) });
    }
}

/// The host's section: the handle that holds it, and a read-only view of the whole of it.
#[derive(Debug)]
pub struct SharedSection {
    handle: OwnedHandle,
    view: View,
}

impl SharedSection {
    /// Creates an unnamed section of `length` bytes backed by the paging file, and maps it
    /// read-only into this process.
    ///
    /// # Errors
    ///
    /// The system's, where the section cannot be created or mapped; an empty `length` is refused.
    pub fn create(length: usize) -> Result<Self, Error> {
        if length == 0 {
            return Err(refused("CreateFileMappingW", "a section of no bytes"));
        }
        let bytes = u64::try_from(length).unwrap_or(u64::MAX);
        let (high, low) = (
            u32::try_from(bytes >> 32).unwrap_or(u32::MAX),
            u32::try_from(bytes & u64::from(u32::MAX)).unwrap_or(u32::MAX),
        );
        // SAFETY: `INVALID_HANDLE_VALUE` asks for a section backed by the paging file; no security
        // attributes, so the default descriptor and a handle this process alone holds; no name.
        let created = unsafe {
            CreateFileMappingW(
                INVALID_HANDLE_VALUE,
                None,
                PAGE_READWRITE,
                high,
                low,
                PCWSTR::null(),
            )
        }
        .map_err(failed("CreateFileMappingW"))?;
        // SAFETY: the call above returned a new handle that nothing else owns.
        let handle = unsafe { OwnedHandle::from_raw_handle(created.0) };
        let view = View::map(HANDLE(handle.as_raw_handle()), FILE_MAP_READ, length)?;
        Ok(Self { handle, view })
    }

    /// The section's length in bytes.
    #[must_use]
    pub fn len(&self) -> usize {
        self.view.length
    }

    /// Whether the section is empty, which [`Self::create`] never makes.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.view.length == 0
    }

    /// Writes a handle to the section into `process`'s handle table with the rights to map it for
    /// reading and writing and no other, and answers its value there.
    ///
    /// # Errors
    ///
    /// The system's, where the handle cannot be duplicated — `process` must have been opened with
    /// `PROCESS_DUP_HANDLE`, which the handle a process's creator holds has.
    pub fn give_to(&self, process: BorrowedHandle<'_>) -> Result<u64, Error> {
        let mut theirs = HANDLE::default();
        // SAFETY: both handles are open for the call, the source this process's own; the new handle
        // lives in `process`'s table and is never used here, only its value read.
        unsafe {
            DuplicateHandle(
                GetCurrentProcess(),
                HANDLE(self.handle.as_raw_handle()),
                HANDLE(process.as_raw_handle()),
                &raw mut theirs,
                (FILE_MAP_READ | FILE_MAP_WRITE).0,
                false,
                DUPLICATE_HANDLE_OPTIONS(0),
            )
        }
        .map_err(failed("DuplicateHandle"))?;
        Ok(theirs.0 as u64)
    }

    /// Copies `into.len()` bytes from `offset` into `into`, or answers `false` and copies nothing
    /// where that range is not inside the section.
    #[must_use]
    pub fn copy_out(&self, offset: usize, into: &mut [u8]) -> bool {
        let Some(end) = offset.checked_add(into.len()) else {
            return false;
        };
        if end > self.view.length {
            return false;
        }
        // SAFETY: `offset..end` is inside the view, checked above, and the view is alive for
        // `&self`; `into` is this process's own memory, which a mapped view cannot overlap. The
        // worker may write the source during the copy — the module's argument: no reference to it
        // exists, and a racing write changes only which bytes arrive.
        unsafe {
            std::ptr::copy_nonoverlapping(
                self.view
                    .address
                    .Value
                    .cast::<u8>()
                    .cast_const()
                    .add(offset),
                into.as_mut_ptr(),
                into.len(),
            );
        }
        true
    }
}

/// The worker's view of a section its host gave it: read-write, written through a slice.
#[derive(Debug)]
pub struct SharedView {
    view: View,
}

impl SharedView {
    /// Maps `length` bytes of the section whose handle in this process is `given`, read-write, and
    /// closes the handle once the view holds the section.
    ///
    /// # Errors
    ///
    /// The system's, where `given` is no section of at least `length` bytes or not one this
    /// process may map for writing; nothing is closed then.
    pub fn map_given(given: u64, length: usize) -> Result<Self, Error> {
        let Ok(value) = usize::try_from(given) else {
            return Err(refused("MapViewOfFile", "a handle past this address space"));
        };
        let handle = HANDLE(std::ptr::without_provenance_mut(value));
        let view = View::map(handle, FILE_MAP_WRITE, length)?;
        // SAFETY: the mapping succeeded, so `handle` names a section in this process's table — the
        // one the host wrote there for this process, which nothing else here holds. The view keeps
        // the section alive without it.
        drop(unsafe { CloseHandle(handle) });
        Ok(Self { view })
    }

    /// The view's length in bytes.
    #[must_use]
    pub fn len(&self) -> usize {
        self.view.length
    }

    /// Whether the view is empty.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.view.length == 0
    }

    /// The `length` bytes from `offset`, to write into, or `None` where that range is not inside
    /// the view.
    pub fn region_mut(&mut self, offset: usize, length: usize) -> Option<&mut [u8]> {
        let end = offset.checked_add(length)?;
        if end > self.view.length {
            return None;
        }
        // SAFETY: `offset..end` is inside the view, checked above, and the slice borrows `self`
        // mutably, so this process makes no second reference while it lives. No other process
        // writes it: the host's view is read-only and the host writes the section by no other
        // route — the module's argument.
        Some(unsafe {
            std::slice::from_raw_parts_mut(self.view.address.Value.cast::<u8>().add(offset), length)
        })
    }
}

#[cfg(test)]
mod tests {
    use std::os::windows::io::BorrowedHandle;

    use windows::Win32::Foundation::{CloseHandle, HANDLE};
    use windows::Win32::System::Memory::{FILE_MAP_EXECUTE, FILE_MAP_READ, FILE_MAP_WRITE};
    use windows::Win32::System::Threading::GetCurrentProcess;

    use super::{SharedSection, SharedView, View};

    /// A section given to this very process maps for writing, what is written there is what the
    /// host's view copies out, and a range past the section is refused on both sides.
    #[test]
    fn a_section_given_and_mapped_carries_what_is_written() {
        let section = SharedSection::create(8192).expect("a section");
        // SAFETY: the current process's pseudo-handle is valid for the process's whole life.
        let this = unsafe { BorrowedHandle::borrow_raw(GetCurrentProcess().0) };
        let given = section.give_to(this).expect("given");
        let mut view = SharedView::map_given(given, 8192).expect("mapped for writing");
        view.region_mut(4096, 4)
            .expect("inside")
            .copy_from_slice(b"ring");
        let mut read = [0u8; 4];
        assert!(section.copy_out(4096, &mut read));
        assert_eq!(&read, b"ring");
        assert!(view.region_mut(8190, 4).is_none(), "past the view");
        assert!(!section.copy_out(8190, &mut read), "past the section");
    }

    /// The handle a worker is given maps for reading and writing and for nothing else: a view that
    /// asks to execute the section is refused, which is the pair's refused half.
    #[test]
    fn a_given_handle_maps_for_writing_and_not_for_execution() {
        let section = SharedSection::create(4096).expect("a section");
        // SAFETY: as above.
        let this = unsafe { BorrowedHandle::borrow_raw(GetCurrentProcess().0) };
        let given = section.give_to(this).expect("given");
        let handle = HANDLE(std::ptr::without_provenance_mut(
            usize::try_from(given).expect("a handle in this address space"),
        ));
        assert!(
            View::map(handle, FILE_MAP_READ | FILE_MAP_EXECUTE, 4096).is_err(),
            "execution was not given"
        );
        assert!(
            View::map(handle, FILE_MAP_WRITE, 4096).is_ok(),
            "writing was"
        );
        // SAFETY: the handle is this test's own, written into this process's table above.
        drop(unsafe { CloseHandle(handle) });
    }

    /// A value that names no section, or a section shorter than the view asked for, maps nothing.
    #[test]
    fn a_handle_that_is_no_section_of_the_length_is_refused() {
        assert!(SharedView::map_given(0, 4096).is_err(), "no handle");
        let section = SharedSection::create(4096).expect("a section");
        // SAFETY: as above.
        let this = unsafe { BorrowedHandle::borrow_raw(GetCurrentProcess().0) };
        let given = section.give_to(this).expect("given");
        assert!(SharedView::map_given(given, 8192).is_err(), "too short");
    }
}
