//! A clock gate that judged none of its figures ends in an exit status of its own (ADR 3958).
//!
//! Principle 2 says a regression fails the gate, and a gate can only fail on a figure it judged. A
//! run whose every clock figure was declined — the load, the device busy, the calibration probe —
//! has measured the machine and nothing else, and before this it exited 0: the turn gate's train of
//! 2026-11-27 read "33 figures banded, 0 judged, 0 outside" and was green (review 2346, Q03). Such a
//! run is neither a pass nor a failure of the program, so it is neither 0 nor the 101 of a failed
//! assertion: it is [`NOT_JUDGED_EXIT`], which `cargo test` passes through unchanged and
//! `tools/state.sh`'s `run` names as `NOT JUDGED` on the section's own line.
//!
//! Included by `#[path]` from `crates/viewer-ui/tests/launch_path.rs` and
//! `crates/render-raster/tests/turn_path.rs`.

use std::io::Write;

/// The exit status of a run that judged none of its figures.
///
/// 3 because it is none of the statuses a run already has: 0 a pass, 1 and 101 a failure, 64 a
/// usage error, 75 a refused fork and 137 a kill (`tools/bounded.sh`).
pub(crate) const NOT_JUDGED_EXIT: i32 = 3;

/// Says on standard output that the run judged none of its figures, and why, and ends the process
/// with [`NOT_JUDGED_EXIT`].
///
/// Written to the process's own standard output rather than through `println!`, because the test
/// harness captures what `println!` writes when `--nocapture` is not given and an exit discards the
/// capture; the line is what a reader of the run is owed whichever way it was started. Called only
/// after every assertion of the run has passed, so a figure that failed fails the run as a failure.
pub(crate) fn exit(prefix: &str, why: &str) -> ! {
    let mut out = std::io::stdout().lock();
    // A run that cannot write its verdict still ends in the status that is the verdict, so a
    // failed write is not allowed to turn it into another one.
    let _ = writeln!(out, "{prefix}: NOT JUDGED — {why}");
    let _ = out.flush();
    std::process::exit(NOT_JUDGED_EXIT)
}
