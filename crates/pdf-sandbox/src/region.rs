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
//! **What the copy writes into was faulted in while the worker decoded** ([`faulted`], ADR 4673).
//! The copy's destination is the image's own memory, fresh for every frame, and a fresh allocation's
//! pages are each faulted in the first time they are written. The parent's thread waits for the
//! worker with nothing else to do, so it touches those pages then, and the copy is a copy alone. The
//! parent's read-only view of a kept region is made once and kept with it, so a later answer is not
//! mapped and populated again (ADR 4674).
//!
//! **One region is kept for the worker's life and used again** (ADR 4503), up to [`KEPT`] bytes.
//! A fresh `memfd` had every page allocated and zeroed by the kernel as the worker first wrote it,
//! eighty megabytes of faults on every frame; a kept one has its pages already, and the worker's
//! writes and the parent's reads are copies alone. It is therefore not sealed against writes, as a
//! region of one request was: the copy is what makes a racing writer harmless. A worker that kept a
//! mapping and wrote during the copy could change only which bytes arrive, which are its own answer's
//! bytes, and a worker could have sent any bytes as its answer.

use std::os::fd::{AsFd as _, BorrowedFd, OwnedFd};

use inherited_descriptors::shared_mapping::Reader;

use rustix::fs::{MemfdFlags, SealFlags};

use crate::SandboxError;
use crate::protocol::Rows;

/// The fewest bytes one thread of the parent's copy out of a region takes.
const COPY_SLICE: usize = 1 << 20;

/// Copies `destination.len()` bytes from the start of `view` into `destination`, or answers `false`
/// where the mapping is shorter.
///
/// Spread over as many threads as rayon's pool has, in parts of at least [`COPY_SLICE`], because one
/// thread is one core's memory bandwidth on an 80-megabyte raster (ADR 4502 measured the spread
/// copy 8 ms faster on one).
///
/// **On scoped threads of its own, never on rayon's pool** (ADR 5110). This runs while the caller
/// holds one of the sandbox's workers, and a thread blocked in a rayon join runs whatever job it
/// steals — on a page of images that is another image's decode, which waits in `Sandbox::take` for
/// a worker. With every worker held by a frame suspended beneath such a steal, none is ever handed
/// back, and the page never finishes: a survey of `batch4`'s 7131 documents hung there with all four
/// of rayon's threads parked in `Sandbox::take`. A scoped thread belongs to no pool and steals
/// nothing.
fn copied_out(view: &Reader, destination: &mut [u8]) -> bool {
    let threads = rayon::current_num_threads().max(1);
    let part = destination
        .len()
        .div_ceil(threads)
        .max(COPY_SLICE)
        .next_multiple_of(COPY_SLICE);
    std::thread::scope(|scope| {
        let mut parts = destination.chunks_mut(part).enumerate();
        // The first part is copied on this thread, which would otherwise only wait.
        let first = parts.next();
        let spawned: Vec<_> = parts
            .map(|(index, into)| {
                scope.spawn(move || view.copy_out(index.saturating_mul(part), into))
            })
            .collect();
        let here = first.is_none_or(|(_, into)| view.copy_out(0, into));
        // A thread that panicked copied nothing it can vouch for.
        spawned
            .into_iter()
            .fold(here, |all, thread| thread.join().unwrap_or(false) && all)
    })
}

/// Copies the rows `rows` places in `view` into `destination`, made `rows.bytes()` long, one row
/// after another; or answers `false` where the mapping is shorter.
///
/// Spread as [`copied_out`] spreads the whole, in parts of whole rows of at least [`COPY_SLICE`]
/// bytes, on scoped threads for [`copied_out`]'s reason (ADR 5110).
fn rows_copied_out(view: &Reader, rows: Rows, destination: &mut [u8]) -> bool {
    if rows.length == 0 {
        return destination.is_empty();
    }
    let threads = rayon::current_num_threads().max(1);
    let per_part = rows
        .count
        .div_ceil(threads)
        .max(COPY_SLICE.div_ceil(rows.length))
        .max(1);
    let copy_part = |index: usize, into: &mut [u8]| {
        into.chunks_mut(rows.length)
            .enumerate()
            .all(|(within, row)| {
                index
                    .checked_mul(per_part)
                    .and_then(|row_index| row_index.checked_add(within))
                    .and_then(|row_index| row_index.checked_add(rows.first))
                    .and_then(|line| line.checked_mul(rows.stride))
                    .and_then(|start| start.checked_add(rows.from))
                    .is_some_and(|offset| view.copy_out(offset, row))
            })
    };
    std::thread::scope(|scope| {
        let mut parts = destination
            .chunks_mut(per_part.saturating_mul(rows.length))
            .enumerate();
        // The first part is copied on this thread, which would otherwise only wait.
        let first = parts.next();
        let spawned: Vec<_> = parts
            .map(|(index, into)| scope.spawn(move || copy_part(index, into)))
            .collect();
        let here = first.is_none_or(|(index, into)| copy_part(index, into));
        // A thread that panicked copied nothing it can vouch for.
        spawned
            .into_iter()
            .fold(here, |all, thread| thread.join().unwrap_or(false) && all)
    })
}

/// The largest region kept between requests, in bytes; a larger answer gets a region of its own,
/// dropped once it is read.
///
/// **A documented choice**: 128 MiB holds the measured frame that asked for keeping
/// (`issue12841_reduced.pdf`'s 5280 × 3792 at four bytes a pixel, 80 MB) with room for a larger
/// photograph, and it is the most of this machine's memory a worker that has decoded one large
/// frame goes on holding for nothing until it ends (ADR 4503).
pub(crate) const KEPT: usize = 128 << 20;

/// The stride at which [`faulted`] touches its allocation: the smallest page size of the targets
/// the region is built for, so every page is written once whatever the size of this machine's pages.
const PAGE: usize = 4096;

/// A destination of `length` bytes whose pages are faulted in now rather than by the copy that
/// fills it ([`Region::take`]).
///
/// One byte a page is written, so the kernel allocates every page of the fresh allocation here, on
/// a thread that would otherwise wait for the worker (ADR 4673). The written value passes through
/// [`std::hint::black_box`]: the allocation is known to be zeroed, and a store of zero the compiler
/// could prove redundant would be removed with the fault it exists to take.
#[must_use]
pub(crate) fn faulted(length: usize) -> Vec<u8> {
    let mut destination = vec![0u8; length];
    for page in destination.chunks_mut(PAGE) {
        if let Some(first) = page.first_mut() {
            *first = std::hint::black_box(0);
        }
    }
    destination
}

/// The parent's half of a region.
#[derive(Debug)]
pub(crate) struct Region {
    object: OwnedFd,
    capacity: usize,
    /// The parent's read-only view of the region, made at the first answer read from it and kept
    /// as long as the region is: a kept region's pages are the same object's at every request, and
    /// mapping and populating eighty megabytes again cost ten milliseconds a frame (ADR 4674).
    view: Option<Reader>,
    /// The length of the region the worker holds mapped, where this region was last sent to it to
    /// be kept, and `None` where the worker holds none of it (ADR 4675). A region sent replaces the
    /// worker's mapping of any other, which the parent has dropped by then.
    held: Option<usize>,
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
        Ok(Self {
            object,
            capacity,
            view: None,
            held: None,
        })
    }

    /// The region's size in bytes, which every request it is sent beside asks for at most.
    pub(crate) fn capacity(&self) -> usize {
        self.capacity
    }

    /// Whether the region is one [`KEPT`] admits keeping after its answer is read.
    pub(crate) fn is_kept(&self) -> bool {
        self.capacity <= KEPT
    }

    /// The length of this region the worker holds mapped, if it holds it ([`Self::set_held`]).
    pub(crate) fn held(&self) -> Option<usize> {
        self.held
    }

    /// Records that this region was sent to the worker, which holds `held` bytes of it mapped
    /// afterwards where it was asked to keep its mapping, and none otherwise.
    pub(crate) fn set_held(&mut self, held: Option<usize>) {
        self.held = held;
    }

    /// The descriptor sent beside the request.
    pub(crate) fn descriptor(&self) -> BorrowedFd<'_> {
        self.object.as_fd()
    }

    /// Checks the region and copies out the `bulk` bytes the worker said it wrote, of the `asked`
    /// bytes the request let it fill, into `destination` made `bulk` bytes long: a [`faulted`]
    /// allocation of `asked` bytes where the caller made one, so the copy takes no fault.
    ///
    /// # Errors
    ///
    /// [`SandboxError::Malformed`] where the seals or the size are not the ones this made, or where
    /// `bulk` is more than the request asked for; [`SandboxError::Connection`] where the kernel
    /// refuses the mapping.
    pub(crate) fn take(
        &mut self,
        asked: usize,
        bulk: u64,
        mut destination: Vec<u8>,
    ) -> Result<Vec<u8>, SandboxError> {
        let bulk = self.checked(asked, bulk)?;
        destination.resize(bulk, 0);
        if bulk == 0 {
            return Ok(destination);
        }
        // A kept region is viewed whole, so that its view serves every later answer; a region of
        // one answer is viewed as far as that answer reaches.
        let view = match self.view.take() {
            Some(view) if view.len() >= bulk => view,
            _ => {
                let length = if self.is_kept() { self.capacity } else { bulk };
                Reader::map_populated(self.object.as_fd(), length)
                    .map_err(SandboxError::Connection)?
            }
        };
        let view = self.view.insert(view);
        if !copied_out(view, &mut destination) {
            return Err(SandboxError::Malformed {
                detail: format!(
                    "{bulk} bytes could not be read from a mapping of {}",
                    view.len()
                ),
            });
        }
        Ok(destination)
    }

    /// [`Self::take`], copying out of the `bulk` bytes only the rows and columns `rows` places
    /// (`Window::within`, which the caller asked of the grid it held the answer to), so the
    /// frame the worker wrote is never copied whole (ADR 6941).
    ///
    /// A region of one answer is mapped without populating it, as far as the window's last row
    /// reaches, so the only pages of it this process ever holds are the ones those rows cross. A
    /// kept region is viewed whole and populated, as [`Self::take`] views it, because its view
    /// serves every later answer.
    ///
    /// # Errors
    ///
    /// As [`Self::take`]'s, and [`SandboxError::Malformed`] where `rows` reach past `bulk`.
    pub(crate) fn take_rows(
        &mut self,
        asked: usize,
        bulk: u64,
        rows: Rows,
        mut destination: Vec<u8>,
    ) -> Result<Vec<u8>, SandboxError> {
        let bulk = self.checked(asked, bulk)?;
        let reach = rows
            .first
            .checked_add(rows.count)
            .and_then(|end| end.checked_mul(rows.stride))
            .filter(|reach| *reach <= bulk && rows.from.saturating_add(rows.length) <= rows.stride)
            .ok_or_else(|| SandboxError::Malformed {
                detail: format!("a window of {rows:?} reaches past an answer of {bulk} bytes"),
            })?;
        destination.resize(rows.bytes(), 0);
        if destination.is_empty() {
            return Ok(destination);
        }
        let view = match self.view.take() {
            Some(view) if view.len() >= reach => view,
            _ if self.is_kept() => Reader::map_populated(self.object.as_fd(), self.capacity)
                .map_err(SandboxError::Connection)?,
            _ => Reader::map(self.object.as_fd(), reach).map_err(SandboxError::Connection)?,
        };
        let view = self.view.insert(view);
        if !rows_copied_out(view, rows, &mut destination) {
            return Err(SandboxError::Malformed {
                detail: format!(
                    "a window of {rows:?} could not be read from a mapping of {}",
                    view.len()
                ),
            });
        }
        Ok(destination)
    }

    /// The `bulk` bytes the worker said it wrote, held to the `asked` bytes the request let it
    /// fill and to the region's own seals and size.
    fn checked(&self, asked: usize, bulk: u64) -> Result<usize, SandboxError> {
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
        Ok(bulk)
    }
}

#[cfg(test)]
mod tests {
    use super::{COPY_SLICE, KEPT, Region, copied_out, faulted};
    use crate::SandboxError;
    use inherited_descriptors::shared_mapping::{Reader, Writer};
    use std::cell::Cell;
    use std::os::fd::{AsFd as _, AsRawFd as _};
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

    /// The copy out of a region runs no job of rayon's pool on the thread that holds the worker
    /// (ADR 5110).
    ///
    /// The deadlock needs a thread that holds one of the sandbox's workers to run, inside its
    /// copy, a job that asks for another; this asserts that the first half cannot happen. A thread
    /// outside a two-thread pool keeps the pool's queue fed with jobs that each note whether the
    /// thread running them is inside a copy, as a page's other images arrive while one is copied.
    /// A copy spread on the pool splits in two, the other thread takes one half, and the copying
    /// thread, finished with its own, runs a queued job while it waits — a rayon join's whole
    /// design. Repeated, so that the copying thread finishing first, about one copy in two, is all
    /// but certain to happen.
    #[test]
    fn the_copy_out_of_a_region_runs_no_job_of_the_pool() {
        thread_local! {
            static COPYING: Cell<bool> = const { Cell::new(false) };
        }
        let length = COPY_SLICE.saturating_mul(2);
        let region = Region::create(length).expect("a region");
        let mut writer = Writer::map(region.descriptor().as_raw_fd(), length).expect("a mapping");
        writer.region_mut(0, length).expect("inside").fill(7);
        drop(writer);
        let view = Reader::map_populated(region.object.as_fd(), length).expect("a view");
        let pool = rayon::ThreadPoolBuilder::new()
            .num_threads(2)
            .build()
            .expect("a pool");
        let ran_inside = Arc::new(AtomicBool::new(false));
        let pending = Arc::new(AtomicUsize::new(0));
        let done = AtomicBool::new(false);
        std::thread::scope(|scope| {
            scope.spawn(|| {
                while !done.load(Ordering::Relaxed) {
                    if pending.load(Ordering::Relaxed) >= 64 {
                        std::thread::yield_now();
                        continue;
                    }
                    pending.fetch_add(1, Ordering::Relaxed);
                    let ran_inside = Arc::clone(&ran_inside);
                    let pending = Arc::clone(&pending);
                    pool.spawn(move || {
                        if COPYING.with(Cell::get) {
                            ran_inside.store(true, Ordering::Relaxed);
                        }
                        pending.fetch_sub(1, Ordering::Relaxed);
                    });
                }
            });
            pool.install(|| {
                for _ in 0..256 {
                    let mut destination = vec![0u8; length];
                    COPYING.with(|copying| copying.set(true));
                    let copied = copied_out(&view, &mut destination);
                    COPYING.with(|copying| copying.set(false));
                    assert!(copied && destination.iter().all(|byte| *byte == 7));
                }
            });
            done.store(true, Ordering::Relaxed);
        });
        assert!(
            !ran_inside.load(Ordering::Relaxed),
            "a job of the pool ran inside a copy, which is where a decode waits for the worker \
             its own thread holds"
        );
    }

    /// What a worker writes reaches the parent, and only as many bytes as it says it wrote.
    #[test]
    fn a_region_carries_what_was_written() {
        let mut region = Region::create(64).expect("a region");
        let mut writer = Writer::map(region.descriptor().as_raw_fd(), 64).expect("a mapping");
        writer
            .region_mut(0, 5)
            .expect("inside")
            .copy_from_slice(b"hello");
        drop(writer);
        assert_eq!(region.take(64, 5, Vec::new()).expect("taken"), b"hello");
    }

    /// A kept region carries each answer in turn: the second request's bytes are read, over the
    /// first's, and a shorter second answer is read to its own length (ADR 4503).
    #[test]
    fn a_kept_region_carries_one_answer_after_another() {
        let mut region = Region::create(64).expect("a region");
        for (answer, asked) in [(&b"first answer"[..], 64), (&b"second"[..], 16)] {
            let mut writer =
                Writer::map_populated(region.descriptor().as_raw_fd(), asked).expect("a mapping");
            writer
                .region_mut(0, answer.len())
                .expect("inside")
                .copy_from_slice(answer);
            drop(writer);
            let bulk = u64::try_from(answer.len()).expect("a short answer");
            assert_eq!(
                region.take(asked, bulk, faulted(asked)).expect("taken"),
                answer
            );
        }
        assert!(region.is_kept());
        assert!(!Region::create(KEPT + 1).expect("a region").is_kept());
    }

    /// A window is copied out of a region as its rows and columns alone, equal to the same window
    /// cut from the whole, in a kept region and in a region of one answer alike; a window the grid
    /// does not hold is not placed, and one placed past the answer is refused (ADR 6941).
    #[test]
    fn a_window_is_copied_out_of_a_region_as_its_rows_and_columns() {
        use crate::protocol::{Jpeg, Window};
        let grid = (5u32, 4u32);
        let whole: Vec<u8> = (0..5 * 4 * 4)
            .map(|byte| u8::try_from(byte).unwrap_or(0))
            .collect();
        let window = Window {
            left: 1,
            top: 2,
            width: 3,
            height: 2,
        };
        let expected = Jpeg {
            samples: whole.clone(),
            components: 3,
            stated_components: 3,
            grid,
            window: None,
        }
        .kept(window);
        assert_eq!(expected.window, Some(window));
        assert_eq!(expected.samples.len(), 3 * 2 * 4);
        assert_eq!(expected.samples.first(), Some(&(2 * 20 + 4)));
        let rows = window.within(grid, whole.len()).expect("inside the grid");
        for capacity in [whole.len(), KEPT + 1] {
            let mut region = Region::create(capacity).expect("a region");
            let mut writer =
                Writer::map(region.descriptor().as_raw_fd(), whole.len()).expect("a mapping");
            writer
                .region_mut(0, whole.len())
                .expect("inside")
                .copy_from_slice(&whole);
            drop(writer);
            let bulk = u64::try_from(whole.len()).expect("a short answer");
            let kept = region
                .take_rows(whole.len(), bulk, rows, faulted(rows.bytes()))
                .expect("taken");
            assert_eq!(kept, expected.samples, "a region of {capacity} bytes");
        }
        for outside in [
            Window { left: 3, ..window },
            Window { top: 3, ..window },
            Window { width: 0, ..window },
        ] {
            assert_eq!(outside.within(grid, whole.len()), None, "{outside:?}");
        }
        assert_eq!(
            window.within(grid, whole.len() - 1),
            None,
            "not whole samples"
        );
        let mut region = Region::create(whole.len()).expect("a region");
        let short = u64::try_from(whole.len() / 2).expect("a short answer");
        let outcome = region.take_rows(whole.len(), short, rows, Vec::new());
        assert!(
            matches!(outcome, Err(SandboxError::Malformed { .. })),
            "{outcome:?}"
        );
    }

    /// An answer that claims more than the request asked for is refused before any read, though
    /// the region itself is larger.
    #[test]
    fn an_answer_longer_than_was_asked_for_is_refused() {
        let mut region = Region::create(64).expect("a region");
        for (asked, bulk) in [(64, 65), (16, 17)] {
            let outcome = region.take(asked, bulk, Vec::new());
            assert!(
                matches!(outcome, Err(SandboxError::Malformed { .. })),
                "{outcome:?}"
            );
        }
    }
}
