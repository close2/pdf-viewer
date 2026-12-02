//! The region a raster goes back in: shared memory the parent makes for one request, the worker
//! writes, and the parent reads only once nothing can write it any more (`doc/questions/A1609`
//! construction 2, ADR 4304).
//!
//! A decoded raster is the largest thing that crosses the boundary — a 5280 × 3792 photograph is
//! eighty megabytes at four bytes a pixel — and through the pipe it was written by the worker,
//! copied by the kernel twice and copied once more on arrival. Through a region it is written once
//! by the worker and copied once by the parent.
//!
//! **The order is the argument.**
//!
//! 1. The parent makes a `memfd`, sizes it to what it asks for, and seals its size
//!    (`F_SEAL_SHRINK`, `F_SEAL_GROW`) before the worker ever sees it, so no mapping of it can lose
//!    its pages to a truncation.
//! 2. It sends the descriptor beside the request (`SCM_RIGHTS`, ADR 3514's passing) and the request
//!    states the region's length, because the worker's filter admits no `fstat`.
//! 3. The worker maps it, writes the bulk, unmaps it and gives the descriptor back before it
//!    answers (`crate::worker`).
//! 4. The parent seals writes (`F_SEAL_WRITE`), which the kernel refuses while any writable mapping
//!    of the object is alive, so a worker that kept one is refused rather than raced. Then it reads
//!    the seals and the size back, checks the answer's length against the length it asked for, and
//!    only then maps the object, read-only, and copies the bulk out.
//!
//! Every request has its own region: a region outlives one answer by nothing, and nothing the worker
//! did to an earlier one can reach a later one.

use std::os::fd::{AsFd as _, BorrowedFd, OwnedFd};

use rustix::fs::{MemfdFlags, SealFlags};

use crate::SandboxError;

/// The parent's half of one request's region.
#[derive(Debug)]
pub(crate) struct Region {
    object: OwnedFd,
    length: usize,
}

impl Region {
    /// Makes a region of `length` bytes and seals its size.
    ///
    /// # Errors
    ///
    /// [`SandboxError::Connection`] with the kernel's error, where it refuses the object.
    pub(crate) fn create(length: usize) -> Result<Self, SandboxError> {
        let system = |error: rustix::io::Errno| SandboxError::Connection(error.into());
        let object = rustix::fs::memfd_create(
            "pdf-sandbox-raster",
            MemfdFlags::CLOEXEC | MemfdFlags::ALLOW_SEALING,
        )
        .map_err(system)?;
        rustix::fs::ftruncate(&object, u64::try_from(length).unwrap_or(u64::MAX))
            .map_err(system)?;
        rustix::fs::fcntl_add_seals(&object, SealFlags::SHRINK | SealFlags::GROW)
            .map_err(system)?;
        Ok(Self { object, length })
    }

    /// The region's length, as the request states it.
    pub(crate) fn length(&self) -> usize {
        self.length
    }

    /// The descriptor sent beside the request.
    pub(crate) fn descriptor(&self) -> BorrowedFd<'_> {
        self.object.as_fd()
    }

    /// Seals the region against writes, checks it, and copies out the `bulk` bytes the worker said
    /// it wrote.
    ///
    /// # Errors
    ///
    /// [`SandboxError::Malformed`] where the worker kept a writable mapping, where the seals or the
    /// size are not the ones this made, or where `bulk` is more than the region the parent asked
    /// for; [`SandboxError::Connection`] where the kernel refuses the mapping.
    pub(crate) fn take(self, bulk: u64) -> Result<Vec<u8>, SandboxError> {
        let malformed = |detail: String| SandboxError::Malformed { detail };
        let bulk = usize::try_from(bulk)
            .ok()
            .filter(|bulk| *bulk <= self.length)
            .ok_or_else(|| {
                malformed(format!(
                    "an answer of {bulk} bytes in a region of {} bytes",
                    self.length
                ))
            })?;
        rustix::fs::fcntl_add_seals(&self.object, SealFlags::WRITE).map_err(|error| {
            malformed(format!(
                "the region could not be sealed against writes ({error}): the worker kept it mapped"
            ))
        })?;
        let sealed = rustix::fs::fcntl_get_seals(&self.object)
            .map_err(|error| SandboxError::Connection(error.into()))?;
        let size = rustix::fs::fstat(&self.object)
            .map_err(|error| SandboxError::Connection(error.into()))?
            .st_size;
        let wanted = SealFlags::SHRINK | SealFlags::GROW | SealFlags::WRITE;
        if !sealed.contains(wanted) || u64::try_from(size).ok() != u64::try_from(self.length).ok() {
            return Err(malformed(format!(
                "the region reads back as {size} bytes under seals {sealed:?}"
            )));
        }
        let mut samples = vec![0u8; bulk];
        if bulk == 0 {
            return Ok(samples);
        }
        let view = inherited_descriptors::shared_mapping::Reader::map(self.object.as_fd(), bulk)
            .map_err(SandboxError::Connection)?;
        if !view.copy_out(0, &mut samples) {
            return Err(malformed(format!(
                "{bulk} bytes could not be read from a mapping of {}",
                view.len()
            )));
        }
        Ok(samples)
    }
}

#[cfg(test)]
mod tests {
    use super::Region;
    use crate::SandboxError;
    use inherited_descriptors::shared_mapping::Writer;
    use std::os::fd::AsRawFd as _;

    /// What a worker writes reaches the parent, and only as many bytes as it says it wrote.
    #[test]
    fn a_region_carries_what_was_written() {
        let region = Region::create(64).expect("a region");
        let mut writer = Writer::map(region.descriptor().as_raw_fd(), 64).expect("a mapping");
        writer
            .region_mut(0, 5)
            .expect("inside")
            .copy_from_slice(b"hello");
        drop(writer);
        assert_eq!(region.take(5).expect("taken"), b"hello");
    }

    /// A worker that keeps its writable mapping past its answer is refused: the write seal is the
    /// kernel's statement that no writer is left, and it cannot be placed while one is.
    #[test]
    fn a_region_still_mapped_for_writing_is_refused() {
        let region = Region::create(64).expect("a region");
        let writer = Writer::map(region.descriptor().as_raw_fd(), 64).expect("a mapping");
        let outcome = region.take(5);
        assert!(
            matches!(outcome, Err(SandboxError::Malformed { .. })),
            "{outcome:?}"
        );
        drop(writer);
    }

    /// An answer that claims more than the region the parent asked for is refused before any read.
    #[test]
    fn an_answer_longer_than_its_region_is_refused() {
        let region = Region::create(64).expect("a region");
        let outcome = region.take(65);
        assert!(
            matches!(outcome, Err(SandboxError::Malformed { .. })),
            "{outcome:?}"
        );
    }
}
