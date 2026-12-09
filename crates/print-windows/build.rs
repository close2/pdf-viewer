//! Names version 6 of the common controls in the manifest of every program this package links for
//! Windows with the MSVC linker (ADR 4542): `TaskDialog`, the question `--choose` puts after the
//! dialog, is exported by that version alone. The library looks the function up when it asks
//! (ADR 4641), so a process without the manifest still starts and asks with `MessageBoxW`; the
//! manifest is what makes `quorra-print`'s question a `TaskDialog`. A host that links the library
//! from another package, `viewer_ffi.dll`'s, gets its own manifest or none. On every other system
//! this script says nothing.

/// The libraries `quorra-print-worker` imports and never calls, loaded at its first call instead of
/// at its start (ADR 5349). The worker decodes in itself (ADR 5289), but `pdf-sandbox`'s start of a
/// decoder is linked with the decode, and that start names `userenv.dll` (its container's profile)
/// and, through the `windows` crate's errors, `combase.dll` and `oleaut32.dll`: three libraries the
/// loader mapped into every worker before its `hello`, 2.4 ms of it on the notebook.
const WORKER_DELAYED: [&str; 3] = ["userenv.dll", "combase.dll", "oleaut32.dll"];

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
        // The MSVC linker's delay-load: the import stays, resolved by `delayimp.lib`'s helper at
        // the first call, which the worker never makes. GNU's linker has no such switch, so a
        // `windows-gnu` worker maps them at its start.
        for library in WORKER_DELAYED {
            println!("cargo::rustc-link-arg-bin=quorra-print-worker=/DELAYLOAD:{library}");
        }
        println!("cargo::rustc-link-arg-bin=quorra-print-worker=delayimp.lib");
    }
}
