#!/usr/bin/env bash
# Compile the portable shipped surfaces and their tests under the same package selection locally
# and in CI. Native toolkit hosts are checked on Linux, where their development files exist.
#
# `x86_64-pc-windows-gnu` is Windows for a Linux machine: the same packages as CI's MSVC target, on
# the toolchain mingw gives this machine, because `check` links nothing and MSVC's build tools exist
# only on Windows. `--lint` runs Clippy where `check` would run, so that the lints the round's tier 1
# holds on Linux are held on the other platforms' `cfg` too (ADR 4537), and it documents the crates
# that are the target's alone, which no Linux rustdoc reads (ADR 5438).
set -euo pipefail

usage() {
    echo 'usage: tools/platform-check.sh [--packages | --lint] <x86_64-pc-windows-msvc|x86_64-pc-windows-gnu|aarch64-apple-darwin>' >&2
    exit 64
}
list=false
command=check
case "${1:-}" in
    --packages) list=true; shift ;;
    --lint) command=clippy; shift ;;
esac
[ "$#" -eq 1 ] || usage
target=$1
documented=()
packages=(pdf-sandbox pdf-render viewer-confined viewer-ui viewer-ffi pdf-transform pdf-retrieve)
# A dependency is compiled as a library only, so its own tests are compiled for no other target
# unless it is named: `confined-transport`'s Windows test code carried two unused imports past this
# gate (ADR 5310). Named here is every workspace crate the shipped ones depend on whose source
# names a platform `cfg` — a crate with none compiles the same everywhere, and Linux's tier 1
# holds it.
packages+=(confined-transport inherited-descriptors pdf-media-worker pdf-model pdf-script
    pdf-script-worker pdf-syntax quorra-sound render-raster viewer-accessibility
    viewer-display-link viewer-host)
case "$target" in
    # `quorra-print` ships in the Windows snapshot (ADR 5197), and its package is Windows' alone.
    # `windows-sandbox` is the layers both of Windows' confined workers are started under (ADR 5285).
    x86_64-pc-windows-msvc | x86_64-pc-windows-gnu)
        packages+=(print-windows windows-sandbox)
        # RFC 0003's Windows face and the core it stands on, which names platform `cfg`s of its
        # own (ADR 5477).
        packages+=(pdf-vfs pdf-vfs-ffi pdf-projfs windows-projection)
        # On Linux these are empty crates, or their types alone, so the rounds' rustdoc reads none
        # of their Windows source; `--lint` documents them here, public and private, where they
        # compile (ADR 5438), as it does `darwin-sandbox` for macOS.
        documented=(print-windows windows-sandbox windows-projection)
        ;;
    aarch64-apple-darwin)
        packages+=(pdf-vfs pdf-vfs-ffi darwin-sandbox)
        documented=(darwin-sandbox)
        ;;
    *) usage ;;
esac
if "$list"; then
    printf '%s\n' "${packages[@]}"
    exit 0
fi
root=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)
cd "$root"
args=("$command" --all-targets --target "$target")
for package in "${packages[@]}"; do args+=(-p "$package"); done
# Encoded flags take precedence over RUSTFLAGS in Cargo. Preserve either form of caller flags,
# then append the mandatory warning policy to the form Cargo will actually use. `RUSTDOCFLAGS` and
# `CARGO_ENCODED_RUSTDOCFLAGS` are the same pair for rustdoc.
deny_warnings() {
    local plain=$1 encoded=$2
    if [ "${!encoded+x}" ]; then
        local separator=$'\x1f'
        export "$encoded=${!encoded}${!encoded:+$separator}-D${separator}warnings"
    else
        export "$plain=${!plain:+${!plain} }-D warnings"
    fi
}
deny_warnings RUSTFLAGS CARGO_ENCODED_RUSTFLAGS
if [ "$command" = check ] || [ "${#documented[@]}" -eq 0 ]; then
    exec cargo "${args[@]}"
fi
cargo "${args[@]}"
# The public documentation is where a link to a private item fails; the private documentation is
# where a broken link in a private item's comment does. Both, as the rounds' rustdoc and the
# merge's `state.sh docs` hold them on Linux.
deny_warnings RUSTDOCFLAGS CARGO_ENCODED_RUSTDOCFLAGS
doc=(doc --no-deps --target "$target")
for package in "${documented[@]}"; do doc+=(-p "$package"); done
cargo "${doc[@]}"
cargo "${doc[@]}" --document-private-items
