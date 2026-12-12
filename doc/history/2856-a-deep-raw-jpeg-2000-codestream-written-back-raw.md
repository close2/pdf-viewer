# 2856 — A deep raw JPEG 2000 codestream written back raw

2026-12-12, `pdf-viewer-lane7`, branch `round-2856` (c34601bfd). The owner's A2308, option 1 (ADR 7053).

- **The writer** (`pdf-jpx-write`): `signed_codestream`, the raw codestream with `Ssiz` sign bits.
- **The redaction** (`pdf-transform`): `OwnRaster`'s colour box became `deep::Container` — a file
  under the stated box or JP2's/T.801's enumeration, or `Codestream`. `jpx_container` picks
  `Codestream` for a bare source of other than one, three or four components with no box; a boxed
  file with no `colr` (which I.5.3 requires) is still refused. Opacity goes back as the last
  component. The report's departures name each such image on its page. The writer is lossless
  whatever the source's wavelet, so reversibility is not a branch.
- **Two components: built end to end.** 20- and 18-bit `/DeviceN` raw codestream → redact → raw
  codestream again, region zero, every other integer as it was, `/DeviceN` carried, one departure.
- **Five and more: the decoder stops it first.** `hayro-jpeg2000`'s `j2c::parse` states a box of its
  own (grey under three components, sRGB from three) and refuses five channels as "too many", so the
  page is refused at its planning decode, as before, and the viewer draws no such image. The writer's
  half is proven alone (five planes, one signed, read back exactly inside a box-less JP2 header).
  The fix is `pdf-sandbox`'s (`jpx_under`), lane 6's crate this round: left, named in ADR 7053 §3.
- **§12.5.6.23 stays `departed`**: Q2308 and ADR 6165 said it would leave, but the note's refusals
  also hold an irreversible component past 24 bits, a 38-bit 0 outside the region, the two-input
  calculator shading, and now the five-component decode. `doc/questions/Q2357` asks.
- A shallow *signed* two-component raw codestream now keeps its signs, raw, not under Flate.

ADR 6165 stage 4 current. Re-read and stamped `how-text-is-selected-and-copied.md#Stage 1` (nothing
changed). No owner audit file edited; manifest unchanged. Ledger: §12.5.6.23 departed → departed.

**Gates.** `final.sh` over `pdf-jpx-write`, `pdf-transform` and every reverse dependency (16
crates), with fuzz, the Windows lint, `pdf-model`'s `jpeg2000` and audit-diff; one run, stamps equal:
fmt, clippy, bins, windows 0; nextest 0 (3530 passed, 45 skipped); jpeg2000, audit-diff (failed 0,
expected 0) and fuzz 0; doc 101 on an ambiguous intra-doc link (`codestream` is a function and a
module), fixed in `pdf-jpx-write`'s doc comment alone, then fmt 0, clippy of `pdf-jpx-write` 0 and doc
0 rerun; conf 100 on this paragraph's placeholder alone, and conformance rerun on the final record:
exit 0.

**Left, in order.** (1) `pdf-sandbox`: a bare codestream of other than one, three or four components
decoded through a box-less JP2 header, then the five-component redaction test turned to a write-back
test. (2) Q2357. (3) `jpx_whole`'s `Sandboxed` sentence blames the budget for every decode failure.

Trap: a writer's round trip is not the path — the decoder reading the *source* gates it first.
