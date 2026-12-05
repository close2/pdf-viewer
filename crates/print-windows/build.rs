//! Names version 6 of the common controls in the manifest of every program this package links for
//! Windows with the MSVC linker (ADR 4542): `TaskDialog`, the question `--choose` puts after the
//! dialog, is exported by that version alone, and a process that imports it without the manifest
//! does not start. Another linker gets no manifest, and `src/abi/ask.rs` asks with `MessageBoxW`
//! there instead. On every other system this script says nothing.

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
}
