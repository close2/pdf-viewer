# 2348 — A redaction with a refused page writes nothing unless asked, and a font only the region used leaves with it

Session 2348, 2026-11-29. ADRs 3961 to 3964. The owner's A1188, and review 2324 findings D02,
D11, D01's glyph half, D06, D07, D08, D15 and D16, under A834: a redaction removes and never covers.

**A1188 (D02).** `redact` now writes no file when any page is refused. The report names each
refused page and its reason, and one more refusal names the output that was not written.
`RedactPlan::on_refusal` (`OnRefusal::WritePartial`, the CLI's `redact --partial-output`) asks for
the rest to be written. That file is named `<stem>.NOT-FULLY-REDACTED<.ext>`, and a warning names
it as not a redacted copy and lists the pages whose covers were not applied. The confined
broker admits that name only when the flag is given. `tests/redact.rs`'s `redact_within` checks
the default for every refused fixture, and its scan skips refused pages only in the partial run.
Every `RedactPlan` literal gained the field, five owner audit tests among them; nothing else in
those tests changed. Seen to fail with the early return planted out (7 tests).

**D11.** The walk records which font objects drew codes inside and outside the region. A font that
showed only the region's codes, is held by the page's own `/Font` and is referred to once in the
document is written without its program, `/ToUnicode`, simple `/Encoding`, `/CharSet` and
`/CIDSet`. The report names it in a departure. The scan now reads each `/ToUnicode` mapping and
each `/Differences` list as words. Seen to fail with the guard planted out: the scan found
`SECRET` in the descriptor, in the raw bytes and in the font's readings.

**Tiling glyph.** `Tr` is tracked. A removed glyph in a filling or stroking mode whose colour is a
pattern enters the pattern as a painted path does (ADR 3946, 1363). Both new tests failed with
the call planted out.

**G3 and G6.** The search elsewhere decodes every stream that does not draw a page (D07) and
compares without letter case. It warns where the removed codes read as no words, and where the
document XMP holds `xmp:Thumbnails` (D06, D08). A copy whose original another page still draws is
named in a warning (D16). The kept run width is stated as a chosen trace in `redact.rs` (D15).
D07, the D08 warning, the case comparison and D16 were each seen to fail with their fix planted
out. The D06 warning was not planted. D12 is left.

**Gates.** fmt 0; clippy `-D warnings --all-targets` (`-p pdf-transform -p pdf-model -p
conformance`) 0; `pdf-sandbox --bins` 0; nextest `--lib --bins --tests` of the three crates 100 with
5205 passed and 1 failed, that one this record's own gates paragraph before it was written, against
the empty manifest; `cargo test -p conformance` 0 (485 passed); rustdoc `-D warnings
--document-private-items -p pdf-transform` 0; `cd fuzz && cargo check --bins` 0. `state.sh --round
2348 launch` 0: 37 figures banded, 0 outside.
