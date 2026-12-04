# 2529 — A JPEG passes through when asked, and a confined print writes glyph runs

2026-12-04, worktree `pdf-viewer-lane6` on main at `532bb629f`. RFC 0017 §6's phase 2, fourth slice;
the owner's `A1835` (PNG default, opt-in passthrough after `pdf-sandbox` validated the bytes).

- **Passthrough (ADR 4493).** `xps::Options::jpeg_passthrough`, off by default. Under print the
  interpreter names each `DCTDecode` codestream (`pdf_render::ImageMark`). An image qualifies where
  the writer places its own opaque samples, its markers pass ECMA-388 §9.1.5.1 (one or three
  components, 8-bit Huffman, no EXIF/ICC/Photoshop segment, a JFIF density or none), and
  `pdf-sandbox`'s decode is the oracle's samples byte for byte — the one test for colour space,
  `/Decode` and `/ColorTransform`. The reader decodes the part through `pdf-sandbox` too.
- **Confined glyphs (ADR 4494).** `Reply::PrintPage` carries the marks, each an index into the
  list's own path or sample table, so the host's marks hold the decoded `Arc`s. A confined print
  of a Helvetica page writes as many runs as one in process, within a level.
- **Unmarked glyphs (ADR 4495).** `pdf_render::UnmarkedGlyphs`: Type 3, stroked (modes 1, 2, 5, 6)
  and clip-only (mode 7), counted under print alone. None occurred below.
- **Samples, 300 dpi** (package; JPEG parts; PNG by reason; read-back max, inked lost):

| sample | PNG only | `--jpeg-passthrough` |
|---|---|---|
| SampleTransparent | 0.197 MB; 0, 0 | 0.197 MB; 0 JPEG; Masked 1; 0, 0 |
| price | 0.501 MB; 1, 0 | **0.388 MB**; 1 JPEG; ByCentres 1, Masked 1; 1, 0 |
| eog-1200dpi | 4.63 MB; 0, 0 | 4.63 MB; 0 JPEG; ByCentres 2; 0, 0 |
| ausgabe1-evince | 3.14 MB; 1, 0 | 3.14 MB; 0 JPEG; NoCodestream 672, ByCentres 5; 1, 0 |

- **Plants.** No equality check: `/Decode [1 0 1 0 1 0]` passes and reads back 255 levels off; marks
  dropped on the wire: the protocol test fails 0 against 5.
- **Fuzz**: a `jpeg-part` seed for `xps_read`. **Ledger**: no row moves (§7.4.8, §8.9.5.2, §9.3.6
  and §9.6.4 are `implemented`).

**Trap.** A worker built under another `-p` set is "built from a different tree": the example's
decodes were refused and every JPEG went PNG as `Undecoded` (safe). Build both in one invocation.
**Found**: the package is not byte-reproducible (197 013 to 197 016 bytes over runs of one build).

**Gates.** fmt 0, clippy `-D warnings --all-targets` 0, rustdoc 0 (`pdf-render`, `pdf-model`,
`viewer-core`, `viewer-confined`, `print-job`); workers 0; nextest `--lib --bins --tests` 4545
passed, no manifest difference; `fuzz` 0; `cargo test -p conformance` 0. **Left**: gradients (ADR
4424's 1/255 stops plus 8-bit quantisation can pass ADR 4448's one level: settle the bound first);
Type 3 glyphs as runs; one JPEG part shared across pages; the package's nondeterminism.
