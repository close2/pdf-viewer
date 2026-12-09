//! Names version 6 of the common controls in the manifest of every program this package links for
//! Windows with the MSVC linker (ADR 4542): `TaskDialog`, the question `--choose` puts after the
//! dialog, is exported by that version alone. The library looks the function up when it asks
//! (ADR 4641), so a process without the manifest still starts and asks with `MessageBoxW`; the
//! manifest is what makes `quorra-print`'s question a `TaskDialog`. A host that links the library
//! from another package, `viewer_ffi.dll`'s, gets its own manifest or none. On every other system
//! this script says nothing.
//!
//! It also delay-loads, for `quorra-print-worker` alone, the libraries the worker imports and never
//! calls (ADR 5349, `windows-sandbox/delay_load.rs`).

#[path = "../windows-sandbox/delay_load.rs"]
mod delay_load;

/// The dependency the manifest states, as the MSVC linker's `/MANIFESTDEPENDENCY` takes it.
const COMMON_CONTROLS: &str = "type='win32' name='Microsoft.Windows.Common-Controls' \
    version='6.0.0.0' processorArchitecture='*' publicKeyToken='6595b64144ccf1df' language='*'";

fn main() {
    println!("cargo::rerun-if-changed=build.rs");
    let windows = std::env::var("CARGO_CFG_TARGET_OS").is_ok_and(|os| os == "windows");
    let msvc = std::env::var("CARGO_CFG_TARGET_ENV").is_ok_and(|env| env == "msvc");
    if windows && msvc {
        // Every linked target of the package — the program, its tests and its examples — links
        // the library, so every one carries the import and needs the manifest.
        println!("cargo::rustc-link-arg=/MANIFEST:EMBED");
        println!("cargo::rustc-link-arg=/MANIFESTDEPENDENCY:{COMMON_CONTROLS}");
    }
    delay_load::delay_unused_imports("quorra-print-worker");
}
