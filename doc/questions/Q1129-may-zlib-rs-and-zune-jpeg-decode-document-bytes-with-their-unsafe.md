# Q1129 — May zlib-rs and zune-jpeg decode document bytes with their own `unsafe`?

Asked by round 2307 (security audit, finding `2307-S10` in `doc/reviews/2307-security-audit/`).
This blocks nothing. Until it is answered, the two decoders stay as they are and the finding stays
open.

## The situation

Principle 3 says "Untrusted input never reaches unsafe code". The tree enforces this for its own
crates with `#![forbid(unsafe_code)]`. Two third-party decoders receive document bytes and carry
`unsafe` of their own. The counts below are `grep -rn unsafe --include=*.rs src`, with comment lines
excluded, so they slightly overstate.

- **`flate2` 1.1.9 on the `zlib-rs` 0.6.6 backend.** zlib-rs has 463 lines and flate2 has 36.
  Neither forbids `unsafe`, and neither links C. It inflates every `FlateDecode` stream in
  `pdf-syntax`, and therefore every content stream, object stream, font program and image of most
  documents.
- **`zune-jpeg` 0.5.15 (the owner's fork) with `zune-core` 0.5.1.** zune-jpeg has 88 lines and
  zune-core has 13. It decodes every `DCTDecode` stream "in this process" (`doc/stack.md:21`).

Both run in the process that holds the document. For the toolkit windows and the C ABI, that process
is unconfined (Q1128).

`doc/stack.md` accounts for the `unsafe` of other dependencies one by one, with an argument for
each: Boa, `mozjpeg-rs` (linked by the confined worker alone *because* of its SIMD `unsafe`), `ipp`,
ICU and `curve25519-dalek`. The deflate row reads only "pure Rust, ~C speed", and nothing records a
principle-3 argument for either decoder. `miniz_oxide`, which is `forbid(unsafe_code)`, is already in
the lock.

## Why this needs the owner

Principle 3's sentence is the owner's. Whether it binds a dependency's `unsafe` or only this tree's
is a reading of it that a round should not settle alone. The precedent cuts both ways: `mozjpeg-rs`
was confined for its `unsafe`, and Boa was accepted with its `unsafe` counted. Inflate is also on
the launch path, so principle 2's measurement decides between two of the options.

## Options, and the measurement each needs

1. **Accept, with written accounting.** An ADR gives each package's count and what reaches it,
   and a conformance sweep holds `doc/stack.md` to the lock: a package that `pdf-syntax` or
   `pdf-model` links, whose source holds `unsafe`, must be named there with its figure. No
   measurement is needed.
2. **Confine.** Inflate and JPEG decoding move into `pdf-sandbox`'s worker, as JBIG2 and JPX
   already have. This needs `launch_path` and `turn_path` with every Flate stream crossing a pipe.
   That is almost certainly prohibitive for Flate, whose output is most of what a page is. It is
   plausible for DCT, whose images are already decoded ahead off the critical path.
3. **Replace.** Flate moves to `miniz_oxide` (no `unsafe`). JPEG moves to a forbid-clean decoder
   or to the confined worker. This needs `launch_path` and `turn_path` for `miniz_oxide` against
   `zlib-rs` on the gate documents, and an inflate microbenchmark over the corpus's streams (ADR
   2915 already measured zlib-rs's AVX2 loop).

## Recommendation

**Measure option 3 for Flate, and take option 2 for DCT. Take option 1 for whichever of the two
stays where it is.**

- If `miniz_oxide` stays inside the launch and turn bands, principle 3 holds for inflate at no
  cost worth keeping zlib-rs for.
- If it does not, the band file records zlib-rs as a measured, accounted exception, which is what
  principle 4 asks of a shortcut.
- DCT decoding already runs ahead of the page, so moving it beside JPX costs latency that the
  ahead-decoding hides. Moving it also takes the 101 lines out of the process that holds the
  document.
