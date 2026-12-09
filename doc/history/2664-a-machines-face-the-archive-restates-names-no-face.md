# 2664 — A machine's face the archive restates names no face

2026-12-09, `pdf-viewer-lane6` on branch `round-2664` (from `round-2661`, 543535e58).

- **The construction (ADR 5517)**: the archive's modified copy of a machine's face is renamed by
  ADR 5493's `modified_name::own`, chosen by the face's authority (`renamed_modified_face`): the
  simple route's restated, fitted or symbolic face, and `machine_cid`'s subset whose advances were
  restated, which renamed nothing before. `own_as` takes a bare `CFF ` program too, and the `CFF `
  rename now reaches a CID-keyed font's Font DICT `FontName`s. A §9.9.2 subset tag stays in front of
  a renamed identity, and `own_subset` gives the dictionaries the copy's name: Table 117 makes a Type
  0 `CIDFont`'s `/BaseFont` the program's `CIDFontName`. A face at its own advances, or only cut to a
  subset, keeps its names. Shipped, pack and operator faces keep A550's Liberation reading.
- **The licence**: an `fsType` forbidding embedding stays the loss `machine-face` (ADR 2773; no new
  entry, ADR 5517 point 5), now held by the test.
- **The test that failed first**: `pdf-transform/tests/archive_machine_face_renamed.rs`, its own
  binary (machine fonts off, the provider port armed with `pdf-model`'s synthetic fixtures). The
  `glyf` and OpenType `CFF ` fixtures at widths 400 against 500, to PDF/A-2b, kept `AuditGlyf` and
  `AuditCFF` in their records on the base tree, and state `QuorraText` after; the fixture at its own
  widths goes in byte for byte; `fsType` 0x0002 is `Unauthorised` with `machine-face`.
- **veraPDF 1.30.3** (`r2664/vera/`): a tagged UA-1 page naming `NimbusSans-Regular` and
  `DejaVuSans` unembedded at 0.9 of Annex D's widths, `archive --to 2b`: Nimbus Sans drawn for both,
  restated and renamed, no record or `CFF ` string naming Nimbus; 2b compliant, 144 rules, none
  failed; UA-1 105 passed, one failed (clause 5, the identification the conversion removes because
  the source did not meet its claim). `qpdf --check` clean. A/B against the base binary: a shipped
  face restated and the machine's face at its own widths differ only in the history's timestamp and
  `/ID`.
- **Brief item 2 was already built**: ADRs 4941, 4957 and 5125 (`Command::TypingLanguage`); the
  viewer's save writes no title, so `SetInformationIn` has no site there (ADR 4941).

**Trap.** A rename that appends strings leaves the old ones in `name` storage: read records, not bytes.

**Left, in order.** (1) A fixture test of `machine_cid`'s rename (a CID-keyed face through the
provider port); the unit test holds `own_subset` alone. (2) Record 2598's left.

**Gates.** Over pdf-font and pdf-transform: fmt 0; clippy `-D warnings --all-targets` 0 and the
Windows lint 0 after one `doc_markdown` fix; the bins 0; nextest `--lib --bins --tests -j 8` under
`xvfb-run -a` with pdf-model, pdf-archive, quorra-draw and viewer-core 6 815 of 6 815, the manifest
expecting none; rustdoc private 0 for both; fuzz check 0; conformance 0 after `git add -N` and two
`// not a repair:` marks; `-p pdf-archive --test corpus` 0 (missed 0, over 0) and `-p pdf-transform
--test archive_corpus` 0.
