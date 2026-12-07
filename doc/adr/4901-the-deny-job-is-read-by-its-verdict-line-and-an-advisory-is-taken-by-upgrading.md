# 4901 — The deny job is read by its verdict line, and an advisory with a fix is taken by upgrading

Session 2587. Status: **accepted**. ADRs 2374, 2950; `deny.toml`; `.github/workflows/ci.yml`'s `deny`.

## Context

CI's `deny` job (`EmbarkStudios/cargo-deny-action@v2`) went red on main in run 47792590444 after a
green run the evening before (47771875350). Both jobs' logs open with the same line:

    error: override toolchain '1.100.0-x86_64-unknown-linux-musl' is not installed: the toolchain
    file at '/github/workspace/rust-toolchain.toml' specifies an uninstalled toolchain

The action's image is `rust:1.85.0-alpine3.20`; rustup reports the pin (ADR 2950) missing and then
installs it ("the active toolchain `1.100.0-x86_64-unknown-linux-musl` has been installed"), so the
line is the image's state before the install and not the failure. The two logs differ in their last
line: `advisories ok, bans ok, licenses ok, sources ok` on the green run, `advisories FAILED` on the
red one, which names two advisories published between them against `serde_json` 1.0.151:
RUSTSEC-2026-0649 (a `RawValue` deserialised from a `Map` skips JSON validation) and
RUSTSEC-2026-0650 (a `RawValue` key bypasses the nesting limit and overflows the stack), both
"Upgrade to >=1.0.157".

## Decision

1. Both lockfiles that hold `serde_json` (`Cargo.lock`, `fuzz/Cargo.lock`) move to 1.0.157 by
   `cargo update -p serde_json`, which moves nothing else. An advisory with a published fix is taken
   by upgrading; `deny.toml`'s `ignore` list stays for advisories with no fix to take or no reach
   into what ships, each with its reason.
2. The action, its image and the pin are unchanged: the toolchain line is the action working as
   designed, and pinning the action or installing the toolchain in the job would change nothing the
   red run showed.
3. `ci.yml` says beside the job that the toolchain line appears on green runs and that the verdict
   is the last line, so the next red run is read from there.

## Consequences

`cargo deny --all-features check` passes locally on the updated lockfile. A new advisory will turn
the job red again with no commit here, which is the job's purpose (ADR 2374 keeps it beside the
others rather than in front of them).
