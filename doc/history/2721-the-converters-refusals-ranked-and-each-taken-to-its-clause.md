# 2721 — The converter's refusals ranked, and each taken to its clause

Lane 4, the PDF/A converter, in `pdf-viewer-lane4` on branch `round-2721` (`main` after 2717).

**Type 3 under the 5855 remedy (ADR 5973).** On this base the row
`fonts/to-unicode-maps-every-shown-code` fires on a Type 3 font. ADR 5886's `ShownCodes` reads its
codes as bytes. The converter's derivation already answers the row through `Naming::Differences`,
the font's own `/Differences` array (Table 112), so no new code was needed. Two tests pin this. A
Type 3 font with `/A` and `/A.sc` and a map of 0x41 alone is derived. Its output conforms at 2u by
ours and by veraPDF 1.30.3. With `/C66` the row is refused by name. Both assert first that the row
fails on the source. Both passed on this base, so they pin the answer rather than change it.

**The refusals over the corpus (ADR 5974).** Each conversion of the cross-check's conversion stage
was run with `--report=json`, so that every refused row is counted. 20 466 conversions: 10 146
written, 10 224 refused, 96 defeated. The ranking by sources each row alone stops is
`pdfa-4f-carries-embedded-files` 2 945 (the target's own), `to-unicode-present` 81, `file-header` 58
(PDF 2.0 at part 2), the 4/4e Information dictionary 29, extension-schema structures 19,
configuration names 18, every-shown-code 17, the role map 17 (Q2218). Below ten sources, each class
keeps its sentence. Every class has its argument written: a target's exclusion, an operator answer,
the fence, or an open question.

The largest open class was read name by name. Of the 72 `NAME_NOT_LISTED` sources at 2u, 47 are
veraPDF or Isartor fixtures, 41 of those Type 3 `triangle`, `striangle` or `square`. The 25 real files
hold Type 3 `n00`, `i0` and `C100`, and TeX and subsetter Type 1 names. None states a character, so
the refusal stands. Its sentence called every name "a subsetter's private label". It now names the
Type 3 font's procedure names beside the subsetter's. The test failed first on the old sentence.
**Sources moved from refused to written: none.**

**Ledger.** §9.6.4 and §9.10.2 were `implemented` and stay so.

**Gates.** One run over `-p pdf-archive-convert`: fmt 0, clippy 0, the Windows lint 0, worker
bins 0, nextest 0 (1136 passed, 24 skipped; no failure, so nothing against
`expected-failures-current.json`), `archive_corpus -- --ignored` 0, rustdoc 0. Conformance failed 1:
this paragraph had no statuses. With them, `--test records` passes.

**Left, in order.** (1) Q2218's answer, which moves up to 17 sources at 2a. (2) Whether level U
may ever carry a stand-in for a name that states no character. §9.10.2 says no, so it is not asked.
(3) Lane 5's `table/fonts.rs` stale comment.
