# 2782 — A content stream drawn only in part, written as the prefix its window drew

Lane 4, the PDF/A converter, in `pdf-viewer-lane4` on branch `round-2782` (`main` after 2778).
ADR 6461; ADRs 6462 to 6468 unused; Q2283 unused.

**The construction (ADR 6461, building ADR 6430).** `drawn_in_part` keeps the bytes the window drew and the
damage it met, bounded by `max_stream_len`. `first_damage` names the stage that refused the whole decode.
`restated` writes the prefix through `written_through_flate`, a sibling of `reencoded_through_flate` that takes
the bytes. It writes one `FlateDecode` stream with every `/Filter` and `/DecodeParms` entry gone. The report's
entry, its sentence and the `xmpMM:History` entry are ADR 3522's. `DRAWN_IN_PART` now refuses only a prefix the
encoder cannot write.

**One writer (ADR 6430's step 3).** Reading `as_drawn::write_places` showed that the run rewrite reads every
stream through `Document::decoded_stream_data`, the whole decode, not the window. A stream only a window decodes
goes into `Drawn::unread` and never into `Drawn::at` (ADR 2803). The other content writers `rewrite_stream` asks
first read the whole decode too. So the restatement is the stream's only writer, and `settled` needs no new
choice. The Status lines of ADR 6430 (step 3's premise) and ADR 6405 (its refusal) say so.

**Tests.** The window test in `damaged_data_as_decoded` is split in two, and both halves failed first. With
nothing authorised the conversion is refused naming `damaged-data-as-decoded`. With `discard` (`as-shown` and
`as-if-printed`, at 2b and 4) the page's stream is the prefix `0 0 10 10 re f \n` under `FlateDecode` alone. It
is held conforming, no page is photographed, and the file's history names the stream. The photographed test
stands. veraPDF finds the four outputs compliant: at 2b, 144 rules and none failed; at 4, 109 and none failed.

**Moved.** No conversion. A census of `doc/pdf.js`, `doc/corpora` and `doc/veraPDF-corpus` (4 387 files) finds
three files with a stream only a window decodes: `poppler-90-0-fuzzed`, `poppler-395-0-fuzzed` and
`PDFBOX-3148-2-fuzzed`. All 24 of their conversions (2b and 4, each shipped profile and none) are still refused,
none of them for the window's prefix. The reasons are an inline image's data extent under the fence, an unstated
appearance, a font repair the output keeps, and a catalog with no page tree.

**Ledger:** no row changed (§7.4.1, §7.4.3 and §7.8.2 stay `implemented`). **The walk:** Stage 3 and the whole
walk rest on `rewrite.rs` and `rewrite/`. Each was re-read whole, nothing in it was false, and both are stamped.

**Gates.** One `final.sh` over `-p pdf-archive-convert`, with `gates_bins` and `archive_corpus` added as the brief
asks: 9 stages, each printing its exit status. This paragraph was written before the run, so the statuses and
the audit difference are in the round's report.

**Left, in order.** (1) A run inside a window's prefix is still photographed or refused (ADR 2803). Writing it
into the prefix would amend that ADR, and no corpus file needs it. (2) Whether an empty `/ToUnicode` destination
maps a code (the font reader's lane). (3) Q2257's answer. (4) ISO 16684-1 section 7.3's text.
