//! A global allocator that counts, so that a hostile-shape test can say how much memory its input
//! made the code under test hold at once (review 2498's construction C8, ADR 4325).
//!
//! `CLAUDE.md` principle 3 asks for "explicit memory and time budgets" against pathological
//! content, and a memory budget nobody measures is a sentence. The audits of reviews 2490 to 2497
//! propose their memory tests "under a counting global allocator", and until this file the tree had
//! none. **Including this file installs it**: the `#[global_allocator]` below is the binary's, so a
//! test binary includes it once, at its root, by `#[path]`, beside `hostile_shapes.rs`, which hands
//! [`count_from_here`] and [`peak`] to `Bounds::counted_by`.
//!
//! # What it counts
//!
//! Nothing, until [`count_from_here`] is called: until then every call is `System`'s with one
//! relaxed load in front of it, so the other tests of a binary that includes this file pay
//! nothing they could measure. From that call on it keeps the bytes live *since the call* and
//! their high-water mark, and refuses — answers null, which the standard library turns into an
//! abort — any allocation that would take the live bytes past the ceiling the call set. A block
//! allocated before the call and freed after it is subtracted from a count that never added it,
//! so the live figure saturates at zero rather than wrapping; the peak is therefore the growth the
//! measured code caused, never more, which is the direction a bound's test wants.
//!
//! The counts are per process. `hostile_shapes::in_a_child` runs one test's body alone in a child
//! process for that reason: a figure shared with a parallel test is a figure about two tests.
//!
//! # Why this file holds `unsafe`
//!
//! `GlobalAlloc` is an `unsafe` trait, and its methods are `unsafe` to call. Every block below
//! forwards the caller's own arguments to `System`, whose contract is the caller's contract, and
//! no byte of a document ever reaches it: what it is handed is a `Layout` and a pointer the
//! standard library made. The crates under test keep `#![forbid(unsafe_code)]`; a test binary is
//! a crate of its own, and this file is included only into those (ADR 4325).

#![allow(
    dead_code,
    reason = "each including test uses the part it needs, and a #[path] module is compiled per crate"
)]

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

/// Whether [`count_from_here`] has been called in this process.
static COUNTING: AtomicBool = AtomicBool::new(false);
/// The bytes allocated since [`count_from_here`] and not yet freed, saturating at zero.
static LIVE: AtomicUsize = AtomicUsize::new(0);
/// The most [`LIVE`] has been since [`count_from_here`].
static PEAK: AtomicUsize = AtomicUsize::new(0);
/// The most [`LIVE`] may become before an allocation is refused.
static CEILING: AtomicUsize = AtomicUsize::new(usize::MAX);

/// `System`, counted from [`count_from_here`] on.
#[derive(Debug)]
pub(crate) struct PeakCounting;

/// The binary's allocator, for the reason the module documentation gives.
#[global_allocator]
static ALLOCATOR: PeakCounting = PeakCounting;

/// Starts counting from zero, and refuses from now on any allocation that would hold more than
/// `ceiling` bytes live at once.
pub(crate) fn count_from_here(ceiling: usize) {
    COUNTING.store(false, Ordering::SeqCst);
    LIVE.store(0, Ordering::SeqCst);
    PEAK.store(0, Ordering::SeqCst);
    CEILING.store(ceiling, Ordering::SeqCst);
    COUNTING.store(true, Ordering::SeqCst);
}

/// The most bytes held live at once since [`count_from_here`], or `None` before it was called.
pub(crate) fn peak() -> Option<usize> {
    COUNTING
        .load(Ordering::SeqCst)
        .then(|| PEAK.load(Ordering::SeqCst))
}

/// The bytes held live now, counted since [`count_from_here`], or `None` before it was called.
pub(crate) fn live() -> Option<usize> {
    COUNTING
        .load(Ordering::SeqCst)
        .then(|| LIVE.load(Ordering::SeqCst))
}

/// Counts `bytes` in, or answers `false` where they would pass the ceiling.
fn admit(bytes: usize) -> bool {
    if !COUNTING.load(Ordering::Relaxed) {
        return true;
    }
    let ceiling = CEILING.load(Ordering::Relaxed);
    let admitted = LIVE.try_update(Ordering::Relaxed, Ordering::Relaxed, |live| {
        live.checked_add(bytes).filter(|now| *now <= ceiling)
    });
    match admitted {
        Ok(before) => {
            PEAK.fetch_max(before.saturating_add(bytes), Ordering::Relaxed);
            true
        }
        Err(_) => false,
    }
}

/// Counts `bytes` out.
fn release(bytes: usize) {
    if COUNTING.load(Ordering::Relaxed) {
        // The closure always answers `Some`, so the update cannot fail.
        let _ = LIVE.try_update(Ordering::Relaxed, Ordering::Relaxed, |live| {
            Some(live.saturating_sub(bytes))
        });
    }
}

// SAFETY: every method forwards to `System` with the caller's own arguments, so each upholds
// `GlobalAlloc`'s contract exactly as far as `System` does; a refusal is a null pointer, which the
// contract allows for any allocation.
unsafe impl GlobalAlloc for PeakCounting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        if !admit(layout.size()) {
            return std::ptr::null_mut();
        }
        // SAFETY: `layout` is the caller's, under the contract `alloc` was called with.
        let block = unsafe { System.alloc(layout) };
        if block.is_null() {
            release(layout.size());
        }
        block
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        if !admit(layout.size()) {
            return std::ptr::null_mut();
        }
        // SAFETY: as for `alloc`.
        let block = unsafe { System.alloc_zeroed(layout) };
        if block.is_null() {
            release(layout.size());
        }
        block
    }

    unsafe fn dealloc(&self, block: *mut u8, layout: Layout) {
        // SAFETY: `block` was allocated by `System` under `layout`, because every allocation
        // this allocator answers is `System`'s.
        unsafe { System.dealloc(block, layout) };
        release(layout.size());
    }

    unsafe fn realloc(&self, block: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        let old_size = layout.size();
        let growth = new_size.saturating_sub(old_size);
        if !admit(growth) {
            return std::ptr::null_mut();
        }
        // SAFETY: `block` was allocated by `System` under `layout` (see `dealloc`), and
        // `new_size` is the caller's, under the contract `realloc` was called with.
        let moved = unsafe { System.realloc(block, layout, new_size) };
        if moved.is_null() {
            release(growth);
        } else {
            release(old_size.saturating_sub(new_size));
        }
        moved
    }
}
