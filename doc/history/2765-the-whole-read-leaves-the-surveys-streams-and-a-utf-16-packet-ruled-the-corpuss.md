# 2765 — The whole read leaves the survey's streams to it, and a UTF-16 packet ruled the corpus's

2026-12-11, `pdf-viewer-lane5` on branch `round-2765` (d5399aa9f, `main` after round 2761).
ADRs 6325 and 6326; 6327 to 6332 unused; Q2266 unused.

**A ruling the standard contradicts (ADR 6326).** veraPDF's `6-7-2-1-t01-fail-e` was ruled against
the corpus. Part 4 holds a metadata stream to ISO 32000-2 §14.3.2, which Issue #296 corrects to ask
for UTF-8, so under ADR 3581 the corpus is right; parts 2 and 3 embed the packet in ISO 32000-1:2008
and are not bound. The ruling is now `SpecAgainstUs`, and three false sentences are corrected
(`table/metadata.rs`'s module comment and serialisation reason, `doc/third-party-data.md`). **The row
is not added**: the converter's census fails on a row it has no answer for, and `pdf-archive-convert`
is lane 4's this batch, so the row and its answer are one change.

**The premise (ADR 6325): the two logs are not equal in general.** A whole decode logs
`syntax/stream-data-damaged` and `-undecodable`; a window's pump logs neither, and `log_issues` leaves
damage to a decoder that, on the pumped route, logs nothing. Planted, a Flate part cut in half: the
survey's reading leaves the class out and a whole decode puts it in. **They are equal over the parts
the survey hands over**: `take_lexing` hands nothing over after any issue, `stated_chain` logs a
chain's repairs on both routes, and a spent allowance's cut is re-recorded at its one kept site. So
`pdf-syntax` is unchanged, and the whole read still decodes every part where the logs differ.

**The census.** No later row at part 4 decodes a page's `/Contents` (the six `table/graphics.rs` sites
read ICC profiles; `read_names` takes the survey's names). Memo misses over the thirty: 14 020 → 9 329.

**Built and measured.** `read_whole` leaves out what `lexed_whole` names; the walk fetches data and
resources only where it lexes. Thirty at PDF/A-4, pinned, three runs: **83.15 G → 80.39 G instructions
(−3.3 %)**. 4 385 files × 6 targets byte-identical (1 188 909 lines), on probes built before ADR 6326's
sentence, which changes that row's unchecked reason (26 148 report lines) and nothing else. The skip's
test failed first (one decode, skip reversed); the damaged-part test pins the premise. Stage 2 of
`how-a-document-becomes-pdfa.md` re-read whole, still true, stamped. Ledger: no row touched.

**Gates.** One `final.sh` over `-p pdf-archive`, stamps equal: fmt 0, clippy 0, bins 0, nextest 0 (476
passed, 4 skipped), doc 0, conformance 0 (537 passed), gates_bins 0, corpus 0, archive_corpus 0,
whole_read 0; audit-diff failed 0, expected 0. windows 101: `viewer-ui`'s test `window_stages` cannot
compile `viewer-host/tests/toolkit_launch/x_lock.rs`'s Unix-only `uid()`, untouched here (last changed
by `cf5124407`); `pdf-archive` was checked and raised nothing.

**Left, in order.** (1) ADR 6326's row with the converter's answer. (2) `read_names` for streams the
survey never opens or with inline images. (3) `note_shown`'s per-string map. (4) The pumped route logs
no damage class (`pdf-model`, `pdf-syntax`). (5) `pdf_model::xmp`'s "states no encoding" (ADR 1004).
