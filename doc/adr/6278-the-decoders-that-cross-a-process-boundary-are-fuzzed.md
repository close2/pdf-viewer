# 6278 — The decoders that cross a process boundary are fuzzed

Session 2759. Status: **accepted** and **built**. Context: CLAUDE.md principle 3 (fuzzing from the
first parser commit; a compromised worker is the adversary); review 2307 finding S12; ADRs 0742,
1439 (every target seeded, with a `seeds.sh` arm and a `doc/verify.md` line). Code:
`fuzz/fuzz_targets/{sandbox_response,media_wire,transport_frame,sound_wire,font_request,script_request}.rs`,
their `fuzz/seed_*.py`, `crates/pdf-sandbox/src/in_process.rs` (`decode_response`).

## Decision

1. **One target per group the finding names.** `sandbox_response` runs the parent's
   `parse_response_header` and `parse_response` (or `region_length` and `parse_response_with`)
   through `pdf_sandbox::decode_response`, a `#[doc(hidden)] pub fn` exposed as `decode_here` is.
   `media_wire` covers `pdf_media_worker::wire`'s seven decoders, `transport_frame` covers
   `frame::parse_header` and a walk over frames, `sound_wire` covers `read_order` and
   `read_reply`, `font_request` covers `pdf_font::provider`'s three, and `script_request`
   covers `pdf_script::wire`'s five. Beyond not panicking, each target checks that a second
   read gives the same result, that decoding and re-encoding round-trips where an encoder
   exists, and the documented bounds.
2. **What is compared byte-wise is compared byte-wise.** A sample is any `f32` a peer wrote, and
   NaN is unequal to itself. `sound_wire`'s first run stopped on its own `==` over a NaN
   sample, not on the decoder, so its re-read is compared by the bytes it re-encodes to.
3. **`Host::next_header`'s interleaving is not reached, and is said to be.** The interleaving of
   resource requests, notices and answers is bound to a live child and its pipes. Driving it from
   bytes needs a seam in `Host`, which is its own change (left, in order, in the record).

## Runs

Each target ran under `tools/bounded.sh --long`, through `tools/fuzz.sh`, at `doc/verify.md`'s
length. The figures are edges and features: the seeds alone, then after the run. None found a
fault in a decoder.

| target | length | runs | seeds alone | after |
|---|---|---|---|---|
| `sandbox_response` | 600 s | 7.3 M | 256 / 302 | 382 / 703 |
| `media_wire` | 600 s | 9.9 M | 416 / 456 | 571 / 961 |
| `transport_frame` | 300 s | 25.2 M | 13 / 17 | 14 / 37 |
| `sound_wire` | 300 s | 6.2 M | 243 / 325 | 299 / 1341 |
| `font_request` | 300 s | 11.6 M | 119 / 129 | 125 / 162 |
| `script_request` | 600 s | 5.1 M | 1072 / 1438 | 2276 / 5146 |
