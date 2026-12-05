//! [`super::gpu_lock`] installed as `raster_gpu`'s device-section hook (ADR 2664).
//!
//! `raster_gpu` says when it begins and ends work on the device — a bring-up, a frame, an upload,
//! and around them the device's whole life — and nothing else; this hook turns each hardware
//! section into a hold on the shared adapter's lock, so that a device holds it from its bring-up to
//! its drop (ADR 2675), and times every section but the lifetime against the hang bound on its own.
//! A test calls [`install`] before its first device, and every device it makes is covered from then
//! on, however many it makes and on whatever thread. Included by `#[path]` beside `gpu_lock.rs`, in
//! a crate that depends on `raster-gpu` (directly or as `render_raster`'s re-export).
//!
//! **It can also say what a device still held when its lifetime section ended** (ADR 4313). A test
//! that hands [`watch`] a handle on a device's `wgpu` device has, from [`at_lifetime_end`], the
//! device allocator's live allocations at the moment the section ended, and compares them with
//! [`held`] afterwards: any difference is device memory freed, or allocated, outside the section —
//! outside the lock, on this card. The record is the process's, so a test that reads it runs in a
//! process of its own, as nextest runs every test.

#![allow(
    dead_code,
    reason = "each including test uses the part it needs, and a #[path] module is compiled per crate"
)]
#![allow(
    clippy::panic,
    reason = "a backend that makes no allocator report stops the test that reads one, by name"
)]
#![allow(
    unused_qualifications,
    reason = "a crate that depends on `wgpu` itself sees `raster_gpu::wgpu` as the same path, and the hook names it so that a crate that does not still compiles"
)]

use std::cell::RefCell;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Instant;

use raster_gpu::{DeviceWork, Section, SectionHook};

thread_local! {
    /// When each open timed section on this thread began, innermost last: `raster_gpu` ends a
    /// bring-up, a frame or an upload on the thread that began it, so they nest per thread.
    static BEGAN: RefCell<Vec<Instant>> = const { RefCell::new(Vec::new()) };
}

/// The hook: a hold for each section on a hardware adapter.
struct LockEachSection;

impl SectionHook for LockEachSection {
    fn begin(&self, section: Section) {
        if section.work == DeviceWork::BringUp {
            super::gpu_lock::note_adapter(&format!("{:?}", section.device_type));
        }
        if section.device_type != raster_gpu::wgpu::DeviceType::Cpu {
            super::gpu_lock::enter(label(section.work));
            if section.work != DeviceWork::Lifetime {
                BEGAN.with(|began| began.borrow_mut().push(Instant::now()));
            }
        }
    }

    fn end(&self, section: Section) {
        if section.work == DeviceWork::Lifetime
            && let Some(device) = locked(&WATCHED).as_ref()
        {
            *locked(&AT_END) = Some(held(device));
        }
        if section.device_type != raster_gpu::wgpu::DeviceType::Cpu {
            super::gpu_lock::leave();
            if section.work != DeviceWork::Lifetime
                && let Some(began) = BEGAN.with(|began| began.borrow_mut().pop())
            {
                super::gpu_lock::ended(label(section.work), began);
            }
        }
    }
}

fn label(work: DeviceWork) -> &'static str {
    match work {
        DeviceWork::BringUp => "bring-up",
        DeviceWork::Frame => "frame",
        DeviceWork::Upload => "upload",
        DeviceWork::Lifetime => "device",
    }
}

/// Installs the hook for this process, once; a second call, or a hook installed by someone else,
/// leaves the installed one in place.
///
/// **Installed whether or not there is a lock to take.** Where no lock file is named — a CI runner,
/// which shares its adapter with nobody — every hold is already nothing (`enter`, `leave` and
/// `ended` return at once), and the hook is still what records [`at_lifetime_end`]: a test of
/// where a device's memory is released asks the same question there, and must not find the
/// section never ended because nobody was there to lock it.
pub(crate) fn install() {
    if !raster_gpu::section_hook_installed() {
        drop(raster_gpu::install_section_hook(Box::new(LockEachSection)));
    }
}

/// What a device's allocator holds at one moment: its live allocations, and their bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Held {
    /// How many allocations are live.
    pub(crate) allocations: usize,
    /// Their bytes, as the allocator counts them.
    pub(crate) bytes: u64,
}

/// What `device`'s allocator holds now.
///
/// # Panics
///
/// Where the backend makes no allocator report (`wgpu`'s GL backend): the report is the
/// instrument, and a test that cannot read it must not pass.
pub(crate) fn held(device: &raster_gpu::wgpu::Device) -> Held {
    let Some(report) = device.generate_allocator_report() else {
        panic!(
            "this adapter's backend makes no allocator report, so what a device holds cannot be \
             read here; run on Vulkan (WGPU_BACKEND=vulkan)"
        )
    };
    Held {
        allocations: report.allocations.len(),
        bytes: report.total_allocated_bytes,
    }
}

/// The device whose allocations are read when a lifetime section ends.
static WATCHED: Mutex<Option<raster_gpu::wgpu::Device>> = Mutex::new(None);
/// What [`WATCHED`] held when the last lifetime section ended since [`watch`].
static AT_END: Mutex<Option<Held>> = Mutex::new(None);

/// A test's lock of one of the records; a test that panicked while holding it left a record that
/// is still the record.
fn locked<T>(record: &Mutex<T>) -> MutexGuard<'_, T> {
    record.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Reads `device`'s allocations at the end of every lifetime section from now on, and forgets the
/// last reading.
pub(crate) fn watch(device: raster_gpu::wgpu::Device) {
    *locked(&WATCHED) = Some(device);
    *locked(&AT_END) = None;
}

/// What the watched device held when a lifetime section last ended, or `None` where none has
/// ended since [`watch`].
pub(crate) fn at_lifetime_end() -> Option<Held> {
    *locked(&AT_END)
}
