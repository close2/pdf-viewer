# 2775 — A content stream asked again through its window, and a packet's declaration respelled with its bytes

Lane 4, the PDF/A converter, in `pdf-viewer-lane4` on branch `round-2775` (`main` after 2771).
ADRs 6405 to 6407; 6408 to 6412 unused; Q2276 unused.

**Main's red test (ADR 6405).** `photographed::a_run_in_a_stream_whose_filter_does_not_decode_whole_is_photographed`
failed: ADR 6357 has the reader log a pumped part's damage as `syntax/stream-data-damaged`, but
section 5.1's search asked each stream only through the whole decode, which refuses an
`ASCII85Decode` group past 2^32 outright (ADR 0587), and so found nothing. ADR 6357's reading won:
the window draws a prefix, and the log is true of it. The search now asks such a stream again
through the window that drew it (`stream_source` for a page's contents, `nested_content_source`
for one the survey opened). Drawn in part, it has no decoded bytes to restate and is refused by its
own sentence, which a photograph lifts. Its test in `damaged_data_as_decoded` failed first.

**The two classes, source by source (ADR 6406).** All 936 stopped 2b conversions were run again;
the same 14 and 14 came back, and each was read against its clause with its loss authorised. The
font maps' 14 stand: lone surrogates (§9.10.3), `/ToUnicode /Identity-H` (Table 121),
`/StandardEncoding` (Table D.1) and names Tables 109 and 112 do not admit (§7.3.5). Thirteen packets
stand: unbound prefixes (ADR 2412), zlib data under no `/Filter` (§7.3.8.2), two malformed
documents, and eight with no leading mark (ISO 16684-1 section 7.1, XML 1.0 section 4.3.3). One
route is found and not built: `balloon_a1b_jp2k`'s NUL as the header's `begin` value.

**The declaration (ADR 6407).** A packet led by a UTF-16 or UTF-32 mark whose XML declaration names
that family is restated with the name respelled `UTF-8`, under `packet-restated-in-utf-8`; one
naming another encoding is refused, the packet's own error under section 4.3.3. The fixture failed
first at every serialisation. veraPDF finds the conversion of a constructed source compliant at 4.

**Moved.** No corpus conversion: no source carries such a declaration, and every refusal read
stands. **Ledger:** no row changed. **The walk:** Stages 2, 3 and 5 and the whole walk rest on
`metadata.rs` and `rewrite.rs`; each was read whole here, nothing was false, and all four stamped.

**Gates.** `final.sh` over `-p pdf-archive-convert` with `gates_bins` and `archive_corpus`, stamps
equal: fmt 0, clippy 0, bins 0, windows 0, nextest 0 (1174 of 1174, 24 skipped), doc 0, conf 0 (539
of 539), gates_bins 0, archive_corpus 0 (8 of 8); audit difference 0 and 0.

**Left, in order.** (1) `balloon_a1b_jp2k`'s header respelled with U+FEFF (ADR 6406). (2) Whether an
empty `/ToUnicode` destination maps a code, for the font reader's lane. (3) The window's prefix
written as the stream, with the run rewrite (ADR 6405). (4) Q2257's answer. (5) ISO 16684-1 section
7.3's text, which would reopen the eight packets no mark leads.
