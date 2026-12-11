# Q2302 — How are the two panic lints turned on?

Source: round 2801; review 2315 findings E16 and E17; ADR 6614 (the census); A875 (the nearest standing answer).
Status: **open** — answered when `A2302-how-are-the-two-panic-lints-turned-on.md` exists beside this file.

## What was found

ADR 6614 counted, on `main` at 406108143, what `clippy::unreachable` and `clippy::indexing_slicing`
would flag. `unreachable` has 51 sites; this round removed three (ADR 6613), three more are non-test
code each with a stated invariant, and 45 are in tests. **The lint has no test exemption**
(`clippy --explain unreachable` states no configuration; `allow-panic-in-tests` does not reach it),
and five of the test sites are in four owner audit tests: `crates/pdf-model/tests/opentype_selection_audit.rs:235`,
`crates/pdf-signature/tests/signature_value_spec_audit.rs:52` and `:316`,
`crates/pdf-syntax/tests/lzw_full_table_audit.rs:37`, `crates/viewer-core/tests/pades_appended_update_spec_audit.rs:52`.
`indexing_slicing` has 1 296 non-test sites and 5 043 in tests, and its exemption for tests exists.

## Why it needs the owner

The round rules forbid editing an owner audit test to make a change pass. A875 lets a toolchain bump
make lint-form edits to one, every assertion unchanged; turning a lint on is not a toolchain bump. And
whether a thousand-site lint is taken at all is a cost only the owner prices.

## The question

1. **`unreachable`**: may the round that turns it on add `#[expect(clippy::unreachable, reason = ...)]`
   at the five owner audit sites — a lint-form edit, every assertion unchanged, listed in its record?
   **Recommendation: yes**, on A875's reading extended to a lint the owner's own audit asked for.
2. **`indexing_slicing`**: which of three?
   (a) workspace-wide with `allow-indexing-slicing-in-tests = true`: 1 296 sites rewritten to `get` or
   given an `#[expect]` with a reason, in one campaign;
   (b) crate by crate, the readers of PDF bytes first — `pdf-syntax` (14 sites), `pdf-ccitt` (8),
   `pdf-colour` (53), `pdf-font` (156), `pdf-model` (183) — each crate's `lib.rs` enabling it with
   `#![warn(clippy::indexing_slicing)]` in its own round, and a conformance test naming which crates do;
   (c) declined, the census kept as a command and an ADR saying why.
   **Recommendation: (b)**, with `allow-indexing-slicing-in-tests = true` set now: the finding's own
   argument is about untrusted bytes, and `pdf-syntax`'s fourteen are one round.

**Meanwhile** neither lint is in the table, and no site was edited for it.
