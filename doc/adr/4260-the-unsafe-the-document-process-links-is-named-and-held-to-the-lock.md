# 4260 — The `unsafe` the document process links is named, and held to the lock

Session 2456. Status: **accepted**. Context: `CLAUDE.md` principle 3; `doc/questions/Q1129` and the
owner's `A1129` (option 1, "an ADR and conformance lockfile sweep accounting for any unsafe-bearing
dependency linked by pdf-syntax or pdf-model"); finding `2307-S10`; ADR 4259 (the inflater's
measured decision); ADR 4019. It cites no clause and moves no ledger row.

## The decision

`doc/stack.md` carries a section, "The `unsafe` the document process links", with two lists: a
table of every package `pdf-syntax` or `pdf-model` links whose source holds `unsafe`, grouped by
what reaches that `unsafe`, each row with its ADR; and a sentence naming every other package of the
same closure, whose source holds none. `tools/conformance/tests/unsafe_dependencies.rs` holds the
two lists to `Cargo.lock` and `fuzz/Cargo.lock`.

## How the sweep decides

- **The closure.** From `pdf-syntax` and `pdf-model` over each lock. A member of this tree is
  entered through its own `Cargo.toml`'s `[dependencies]` and `[target.….dependencies]`, so its test
  and build dependencies do not count; any other package through every dependency its lock entry
  lists, because a lock does not say which of them are build-time or procedural macros, nor which
  platform they are for. The closure is therefore larger than a Linux binary's — procedural macros,
  Windows' and UEFI's system crates and a few optional features nothing here turns on are in it — and
  the table has rows saying so. Larger is the direction a sweep whose failure is an omission can
  afford.
- **Whether a package carries `unsafe`: a named list, checked against the source where it is.** The
  list decides, because a scan alone needs every package unpacked under `$CARGO_HOME`, which a fresh
  checkout or a job that built only `conformance` lacks, and a gate whose answer depends on what a
  machine downloaded says different things to different rounds. Where the source is unpacked, the
  sweep scans it — every `.rs` file outside `tests`, `benches`, `examples` and `fuzz`, with comments
  and string and character literals blanked by a small scanner — and fails a package listed as
  carrying none whose code has the word, and a table row whose code has none. A line-by-line `//`
  cut was the first scanner and miscounted five packages that forbid `unsafe` (`ctutils` says so in
  its `forbid` attribute's reason string, `xmlparser`, `hayro-jbig2` and `hayro-jpeg2000` in a `/*!`
  block, `thiserror-impl` names the keyword in a string); the test calibrates the scanner on each
  shape.
- **The figures are the command's.** The sweep prints each package's line count; `doc/stack.md`
  names packages and what reaches them, never counts (`CLAUDE.md`, "Where knowledge lives").

## The figures at this session

142 packages in each lock's closure, the same in both; 79 named with `unsafe`, 63 without. What
reaches a document's bytes, the rows that matter to principle 3, with their lines of code holding
`unsafe` at this lock:

| package | lines | reached by |
|---|---|---|
| `zlib-rs` 0.6.9, `flate2` 1.1.9 | 462, 36 | every `FlateDecode` stream (ADR 4259) |
| `zune-jpeg` 0.5.15 | 79 | every `DCTDecode` stream, until it is confined (A1129 option 2) |
| `font-types` 0.12.6, `bytemuck` 1.25.2 | 3, 323 | embedded font programs, through `read-fonts` |
| `aes`, `sha2`, `md-5`, `sha1` and the signature stack (`der`, `crypto-bigint`, `curve25519-dalek`, …) | 146, 50, 1, 7, … | ciphertext, signed byte ranges, a signature's DER |
| `unicode-bidi`, `unicode-normalization`, ICU4X's data structures | 1, 5, … | a document's text as `char`s over compiled-in tables |

`miniz_oxide` 0.8.9 and `zune-core` 0.5.1 carry none (`Q1129` counted 13 in `zune-core`; those lines
are comments).

## What is not done

The accounting is option 1, and it says what reaches each row; it does not argue each package's
`unsafe` sound, which no round can do for 79 packages and which the owner did not ask. Moving
`zune-jpeg` to the confined worker is the next round's (A1129, option 2), and its row leaves the
table's first group when it does.
