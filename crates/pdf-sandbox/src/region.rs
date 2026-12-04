//! The region a raster goes back in: shared memory the parent makes, the worker writes, and the
//! parent copies out of (`doc/questions/A1609` construction 2, ADRs 4304 and 4503).
//!
//! A decoded raster is the largest thing that crosses the boundary — a 5280 × 3792 photograph is
//! eighty megabytes at four bytes a pixel — and through the pipe it was written by the worker,
//! copied by the kernel twice and copied once more on arrival. Through a region it is written once
//! by the worker and copied once by the parent.
//!
//! **The order is the argument.**
//!
//! 1. The parent makes a `memfd`, sizes it, and seals its size (`F_SEAL_SHRINK`, `F_SEAL_GROW`)
//!    before the worker ever sees it, so no mapping of it can lose its pages to a truncation.
//! 2. It sends the descriptor beside each request (`SCM_RIGHTS`, ADR 3514's passing), and the
//!    request states how many of its bytes the answer may fill, because the worker's filter admits
//!    no `fstat`.
//! 3. The worker maps that many bytes, writes the bulk, unmaps them and gives the descriptor back
//!    before it answers (`crate::worker`).
//! 4. The parent reads the seals and the size back, checks the answer's length against the length
//!    it asked for, maps the object read-only, and copies the bulk out through a pointer, never a
//!    reference (`inherited_descriptors::shared_mapping`'s argument).
//!
//! **One region is kept for the worker's life and used again** (ADR 4503), up to [`KEPT`] bytes.
//! A fresh `memfd` had every page allocated and zeroed by the kernel as the worker first wrote it,
//! eighty megabytes of faults on every frame; a kept one has its pages already, and the worker's
//! writes and the parent's reads are copies alone. It is therefore not sealed against writes, as a
//! region of one request was: the copy is what makes a racing writer harmless. A worker that kept a
//! mapping and wrote during the copy could change only which bytes arrive, which are its own answer's
//! bytes, and a worker could have sent any bytes as its answer.

use std::os::fd::{AsFd as _, BorrowedFd, OwnedFd};

use rayon::iter::{IndexedParallelIterator as _, ParallelIterator as _};
use rayon::slice::ParallelSliceMut as _;
use rustix::fs::{MemfdFlags, SealFlags};

use crate::SandboxError;

/// The bytes one task of the parent's copy out of a region takes.
const COPY_SLICE: usize = 1 << 20;

/// The largest region kept between requests, in bytes; a larger answer gets a region of its own,
/// dropped once it is read.
///
/// **A documented choice**: 128 MiB holds the measured frame that asked for keeping
/// (`issue12841_reduced.pdf`'s 5280 × 3792 at four bytes a pixel, 80 MB) with room for a larger
/// photograph, and it is the most of this machine's memory a worker that has decoded one large
/// frame goes on holding for nothing until it ends (ADR 4503).
pub(crate) const KEPT: usize = 128 << 20;

/// The parent's half of a region.
#[derive(Debug)]
pub(crate) struct Region {
    object: OwnedFd,
    capacity: usize,
}

impl Region {
    /// Makes a region of `capacity` bytes and seals its size.
    ///
    /// # Errors
    ///
    /// [`SandboxError::Connection`] with the kernel's error, where it refuses the object.
    pub(crate) fn create(capacity: usize) -> Result<Self, SandboxError> {
        let system = |error: rustix::io::Errno| SandboxError::Connection(error.into());
        let object = rustix::fs::memfd_create(
            "pdf-sandbox-raster",
            MemfdFlags::CLOEXEC | MemfdFlags::ALLOW_SEALING,
        )
        .map_err(system)?;
        rustix::fs::ftruncate(&object, u64::try_from(capacity).unwrap_or(u64::MAX))
            .map_err(system)?;
        rustix::fs::fcntl_add_seals(&object, SealFlags::SHRINK | SealFlags::GROW)
            .map_err(system)?;
        Ok(Self { object, capacity })
    }

    /// The region's size in bytes, which every request it is sent beside asks for at most.
    pub(crate) fn capacity(&self) -> usize {
        self.capacity
    }

    /// Whether the region is one [`KEPT`] admits keeping after its answer is read.
    pub(crate) fn is_kept(&self) -> bool {
        self.capacity <= KEPT
    }

    /// The descriptor sent beside the request.
    pub(crate) fn descriptor(&self) -> BorrowedFd<'_> {
        self.object.as_fd()
    }

    /// Checks the region and copies out the `bulk` bytes the worker said it wrote, of the `asked`
    /// bytes the request let it fill.
    ///
    /// # Errors
    ///
    /// [`SandboxError::Malformed`] where the seals or the size are not the ones this made, or where
    /// `bulk` is more than the request asked for; [`SandboxError::Connection`] where the kernel
    /// refuses the mapping.
    pub(crate) fn take(&self, asked: usize, bulk: u64) -> Result<Vec<u8>, SandboxError> {
        let malformed = |detail: String| SandboxError::Malformed { detail };
        let bulk = usize::try_from(bulk)
            .ok()
            .filter(|bulk| *bulk <= asked.min(self.capacity))
            .ok_or_else(|| {
                malformed(format!(
                    "an answer of {bulk} bytes where {asked} of a region of {} were asked for",
                    self.capacity
                ))
            })?;
        let sealed = rustix::fs::fcntl_get_seals(&self.object)
            .map_err(|error| SandboxError::Connection(error.into()))?;
        let size = rustix::fs::fstat(&self.object)
            .map_err(|error| SandboxError::Connection(error.into()))?
            .st_size;
        let wanted = SealFlags::SHRINK | SealFlags::GROW;
        if !sealed.contains(wanted) || u64::try_from(size).ok() != u64::try_from(self.capacity).ok()
        {
            return Err(malformed(format!(
                "the region reads back as {size} bytes under seals {sealed:?}"
            )));
        }
        let mut samples = vec![0u8; bulk];
        if bulk == 0 {
            return Ok(samples);
        }
        let view =
            inherited_descriptors::shared_mapping::Reader::map_populated(self.object.as_fd(), bulk)
                .map_err(SandboxError::Connection)?;
        // A mebibyte a task across the pool, as the worker wrote it (`protocol::encode_response_into`):
        // the copy and the faults of the fresh destination's pages are spread over the threads
        // rather than taken on one (ADR 4502).
        let copied = samples
            .par_chunks_mut(COPY_SLICE)
            .enumerate()
            .all(|(index, into)| view.copy_out(index.saturating_mul(COPY_SLICE), into));
        if !copied {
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
    use super::{KEPT, Region};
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
        assert_eq!(region.take(64, 5).expect("taken"), b"hello");
    }

    /// A kept region carries each answer in turn: the second request's bytes are read, over the
    /// first's, and a shorter second answer is read to its own length (ADR 4503).
    #[test]
    fn a_kept_region_carries_one_answer_after_another() {
        let region = Region::create(64).expect("a region");
        for (answer, asked) in [(&b"first answer"[..], 64), (&b"second"[..], 16)] {
            let mut writer =
                Writer::map_populated(region.descriptor().as_raw_fd(), asked).expect("a mapping");
            writer
                .region_mut(0, answer.len())
                .expect("inside")
                .copy_from_slice(answer);
            drop(writer);
            let bulk = u64::try_from(answer.len()).expect("a short answer");
            assert_eq!(region.take(asked, bulk).expect("taken"), answer);
        }
        assert!(region.is_kept());
        assert!(!Region::create(KEPT + 1).expect("a region").is_kept());
    }

    /// An answer that claims more than the request asked for is refused before any read, though
    /// the region itself is larger.
    #[test]
    fn an_answer_longer_than_was_asked_for_is_refused() {
        let region = Region::create(64).expect("a region");
        for (asked, bulk) in [(64, 65), (16, 17)] {
            let outcome = region.take(asked, bulk);
            assert!(
                matches!(outcome, Err(SandboxError::Malformed { .. })),
                "{outcome:?}"
            );
        }
    }
}
