# 2710 — The Type 3 silences, and the converter read against the validator

2026-12-10, `pdf-viewer-lane5` on branch `round-2710` (b563f3682, `main`).

**`029016` (ADR 5885).** The presence row's silence was not the survey's budget: both Type 3 fonts
were surveyed whole and show `/C32`. It was the first exemption. `to_unicode_owed` excused a font whose
`/BaseEncoding` was `WinAnsiEncoding` whatever its `/Differences` named. ISO 32000-1 §9.10.2 states
the predefined-encoding route apart from the Differences route, and Table 112 makes a Type 3 font's
Differences "the complete character encoding". `pdf_font::stated::uses_a_predefined_encoding` now
excuses a dictionary only while its Differences name no glyph. Type 3 stays inside the second
exemption (ADRs 0924, 4887). Tests in `pdf-font` and `pdf-archive` failed first. `029016` at 2u is
now refused.

**Type 3 codes (ADR 5886).** Two minimal sources showed that ADRs 5855's and 5858's rows skipped every
Type 3 font: they read codes through `LoadedFont`, which refuses one. §9.4.3 makes a simple font's
codes its bytes, and `ShownCodes` reads them that way. The test failed first.

**The converter read against the validator (ADR 5887).** There is one source per consequence, each
converted and then judged by ours and by veraPDF. The table and each ADR's new consequence line hold
the results. Lane 4 owes three things: restate a `Seq` container as a `Bag` (5853), merge an unlisted
property into its namespace's description (5854), and write Type 1/3 maps from listed names (5855).
5856's remedy meets part 2, and 5857 and 5858 refuse by name.

**The cross-check after** (`tools/archive-cross-check.py`, its build now naming `quorra-transform`,
where the converter's binary moved): 282 conversions, 134 written (138 before), 13 veraPDF-only rules
(15 before). 6.2.11.7.2-1 and 6.6.2.3.3-1 are gone. Of the 13, every rule but one is ruled in
ADR 5859 or `doc/pdfa-blocking-issues.md`. That rule is 6.2.11.4.2-1 on two veraPDF-corpus sources
whose `/CharSet` names glyphs their CFF program does not define. Ours checks completeness only.
Reading Table 122 through section 5.1 is **deferred** (ADR 5888), not taken.

**Gates.** The round's `final.sh` runs over `-p pdf-font -p pdf-archive -p pdf-model`. `pdf-model` is in
the set because its ISO 14289-1 checks read `to_unicode_owed`. The script also runs the `pdf-archive`
corpus stage, `pdf-transform --test archive`, `archive_corpus`, and `quorra-transform` in the worker
build. On the source before its last fixes: fmt 0, bins 0, doc 0, corpus 0 (1 passed),
transform_archive 0 (888 passed), archive_corpus 0 (8 passed). Clippy failed (`large_enum_variant`),
nextest passed 4453 of 4454, and conformance failed 4. Every failure was this round's own: a `§`
after ISO 32000-1, a status, and a path. The rerun's exits are in the report.

**Left, in order.** (1) ADR 5888's reading, then the row in both families. (2) Lane 4's three lines
above. (3) 5854's one-description reading, if section 6.6.2.3's text says more than this tree has read.
