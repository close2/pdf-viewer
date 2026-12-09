//! The libraries a confined worker imports through this crate and never calls, loaded at their
//! first call instead of at the worker's start (ADRs 5349, 5437).
//!
//! **Not compiled into `windows-sandbox`.** It is part of the build script of each package that
//! links such a worker, which includes it with `#[path = "../windows-sandbox/delay_load.rs"]`: a
//! build script may not depend on a library crate, and the list belongs beside the code that makes
//! it necessary. `confined-transport/build_stamp.rs` is the construction this follows.
//!
//! **Why a worker carries them at all.** `pdf-sandbox` chooses its decoder's isolation at run time,
//! so a worker that sets `Isolation::InProcess` and never starts a decoder still links this
//! crate's start of one. That start names `userenv.dll` (the container's profile) and, through the
//! `windows` crate's errors, `combase.dll` and `oleaut32.dll`, and the loader maps and initialises
//! all three into the worker before its first statement: 2.4 ms of the print worker's `hello` on
//! the notebook (ADR 5349).

/// The three libraries, as the MSVC linker's `/DELAYLOAD` names them.
const DELAYED: [&str; 3] = ["userenv.dll", "combase.dll", "oleaut32.dll"];

/// Tells cargo to link the program `bin` of the package being built with [`DELAYED`] delay-loaded,
/// where the target is Windows and the linker MSVC's; elsewhere it says nothing.
///
/// The import stays in the program and is resolved by `delayimp.lib`'s helper at its first call,
/// so a worker that does call one still works, a call later. GNU's linker has no delay-load switch:
/// a `windows-gnu` worker maps the three at its start.
pub(crate) fn delay_unused_imports(bin: &str) {
    // Relative to the including package's directory, which is a sibling of this crate's.
    println!("cargo::rerun-if-changed=../windows-sandbox/delay_load.rs");
    let windows = std::env::var("CARGO_CFG_TARGET_OS").is_ok_and(|os| os == "windows");
    let msvc = std::env::var("CARGO_CFG_TARGET_ENV").is_ok_and(|env| env == "msvc");
    if windows && msvc {
        for library in DELAYED {
            println!("cargo::rustc-link-arg-bin={bin}=/DELAYLOAD:{library}");
        }
        println!("cargo::rustc-link-arg-bin={bin}=delayimp.lib");
    }
}
