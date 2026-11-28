Status: complete
Given: 2026-11-28, in conversation — transcribed by the round
Owes: measure miniz_oxide against zlib-rs on launch_path, turn_path, and the corpus inflate benchmark (replacing zlib-rs if bands hold, else keeping zlib-rs under option 1 accounting); move DCTDecode (zune-jpeg) into pdf-sandbox's confined worker (option 2); add an ADR and conformance lockfile sweep accounting for any unsafe-bearing dependency linked by pdf-syntax or pdf-model (option 1)

> all others agreed (Q1129: Measure Option 3 for Flate + Option 2 for DCT, falling back to Option 1 written accounting + lockfile sweep for whichever stays)

Reading:
Adopt the recommendation: measure Option 3 (`miniz_oxide`) for `FlateDecode` against `zlib-rs` on `launch_path`, `turn_path`, and an inflate microbenchmark (switching to `miniz_oxide` if the bands hold, otherwise keeping `zlib-rs` as a measured exception), take Option 2 for `DCTDecode` (moving `zune-jpeg` into `pdf-sandbox`'s confined worker beside JBIG2 and JPX), and take Option 1 (ADR accounting plus a conformance sweep tying `doc/stack.md` to `Cargo.lock`) for whichever decoder stays in the document process.
