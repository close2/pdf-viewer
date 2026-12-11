# 6461 — A content stream drawn only in part is written as its window's prefix, and has one writer

Session 2782. Status: **accepted**; built. Builds ADR 6430's construction and amends ADR 6405's
refusal. Context: `crates/pdf-archive-convert/src/base_standard.rs` (`restated`, `first_damage`,
`drawn_in_part`, `settled`), `crates/pdf-archive-convert/src/rewrite/streams.rs`
(`written_through_flate`, the order of `rewrite_stream`), `crates/pdf-archive-convert/src/as_drawn.rs`
(`write_places`); ADR 6430 (the reading), ADR 3522 (the loss), ADR 2803 and ADR 2638 (the run
rewrite), ADR 6405 (the search through the window); ISO 32000-2 §7.4.1, §7.4.3 and §7.8.2; ISO
19005-2 and ISO 19005-4 section 5.1.

## Context

ADR 6430 read a content stream's window prefix, written as the stream's data, as ADR 3522's loss
`damaged-data-as-decoded`, and set out four steps. Its third step assumed that the run rewrite reads
a page through `stream_source`, the window, and so might write the same stream again from the same
or from other bytes. It asked `settled` to choose one writer per stream.

## Decision

1. **The prefix is kept.** `drawn_in_part` returns the bytes the window drew and the damage it met,
   bounded by the document's `max_stream_len`. Past that bound the stream is not found, because
   the whole decode refuses there as a bound and not as damage. `first_damage` names the stage that
   refused the whole decode. That is the stage after every stage its walk passed: `ASCII85Decode`
   for a group past 2^32, which §7.4.3 says "shall cause an error".
2. **The prefix is written through `rewrite::written_through_flate`.** This sibling of
   `reencoded_through_flate` takes the bytes, since the whole decode refuses them. It writes one
   `FlateDecode` stream with every `/Filter` and `/DecodeParms` entry gone, because the bytes are
   past every stage the producer named and a content stream has no image codec. The report's entry,
   its sentence, the `xmpMM:History` entry and the grants are ADR 3522's, unchanged. `DRAWN_IN_PART`
   now refuses only a prefix the encoder cannot write, and a photograph still lifts it.
3. **Step 3's premise is false, so the stream is written once without a new rule in `settled`.**
   `as_drawn::write_places` reads every stream through `Document::decoded_stream_data`, which is
   the whole decode and not the window. A stream whose whole decode refuses goes into
   `Drawn::unread` and never into `Drawn::at`, as ADR 2803's third point says. The other content
   writers `rewrite_stream` asks first are the hexadecimal digit, the marked languages, the Type 3
   width and the ASCII restatement. Each reads the whole decode too. The integer rewrite asked
   after it refuses a stream another writer holds. So the restatement is the only writer of such a
   stream, and `settled` keeps its one rule for it: a stream a photograph takes off its page is not
   written. A run inside the prefix still leaves its page to the photograph or to the fence (ADR
   2803).
4. **Test first.** `damaged_data_as_decoded`'s window test is split in two, and both failed first.
   With nothing authorised the conversion is refused naming `damaged-data-as-decoded`. With
   `discard` (`as-shown` and `as-if-printed`, at 2b and 4) the stream is written as the prefix under
   `FlateDecode` and held conforming. `photographed::a_run_in_a_stream_whose_filter_does_not_decode_whole_is_photographed`
   stands.

## Consequences

- veraPDF finds the four fixture outputs compliant: at 2b, 144 rules and none failed; at 4, 109 and
  none failed.
- Under `as-if-printed`, a page whose only fault is such a stream is written with its prefix and is
  not photographed, because the restatement is the first pass's answer.
- A census of `doc/pdf.js`, `doc/corpora` and `doc/veraPDF-corpus` (4 387 files) finds three files
  with a stream only a window decodes: `poppler-90-0-fuzzed`, `poppler-395-0-fuzzed` and
  `PDFBOX-3148-2-fuzzed`. All 24 of their conversions (2b and 4, under each shipped profile and
  under none) are still refused, and none of them for the window's prefix. So no conversion moved.
- A run inside a window's prefix is still photographed or refused. Writing it into the prefix would
  amend ADR 2803, and none of the three files would be written if it were: `poppler-90-0-fuzzed`,
  the one whose page holds such a run, is refused at section 5.1 by an inline image's data extent
  under the fence as well.
