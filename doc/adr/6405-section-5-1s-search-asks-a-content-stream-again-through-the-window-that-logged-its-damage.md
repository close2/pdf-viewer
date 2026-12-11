# 6405 — Section 5.1's search asks a content stream again through the window that logged its damage

Session 2775. Status: **implemented**. Amended by ADR 6461: a stream found this way is written as
its window's prefix at `damaged-data-as-decoded` (ADR 6430), and `DRAWN_IN_PART` refuses only a
prefix the encoder cannot write. Amends ADR 3521's search. Context:
`crates/pdf-archive-convert/src/base_standard.rs` (`restated`, `first_damage`, `drawn_in_part`);
ADR 6357 (a pumped part logs its damage as a whole decode does), ADR 3521 (section 5.1 over the
log), ADR 3522 (damaged data written as decoded), ADR 0587 (the prefix that belongs to one route
only), ADR 2803 (the photograph); ISO 32000-2 §7.4.3, ISO 19005-2 and ISO 19005-4 section 5.1.

## Context

Since ADR 6357, `photographed::a_run_in_a_stream_whose_filter_does_not_decode_whole_is_photographed`
failed on `main`. The page's content stream is `ASCII85Decode` data ending in a group past 2^32,
which §7.4.3 says shall cause an error. The window draws the groups before it and now logs
`syntax/stream-data-damaged` at the file; the whole decode refuses the data and logs
`syntax/stream-data-undecodable`, as it did before. Section 5.1's answer to the first class
searched every stream the output carries by its whole decode, found none damaged, and refused the
conversion because "no stream object of the file decodes that way when asked again". That is false
of this file: the page's own stream decodes that way, as the reader read it.

## Which reading won

ADR 6357's. Its log is the reader's account of what it read in place of the file's data, and the
window read a prefix, so "damaged" is true of the reading that drew the page. ADR 6357 named this
very case: each route logs what it reported. Logging the whole decode's class for the window instead
would make the log false of that reading, so `pdf_model` is not touched. The converter was wrong.
Its search asked only the whole decode, which was the only route logging the class when ADR 3521
was written. It now asks a stream again by the route that read it.

## Decision

- **`first_damage` walks the whole decode first, as before.** Where a stage refuses before any
  stage reported damage, and the stream is one the reader draws, it asks the window the reader
  takes: `Document::stream_source` for a page's `/Contents` part, and
  `Document::nested_content_source` for a form, pattern, glyph or appearance the survey opened.
  The stream is found where that window meets damage after a prefix came out. That is the content
  reader's own test for the class; an empty prefix is its `Undecodable`. The nested source is asked
  rather than a fresh pump because the memo decodes a small nested stream whole, and no window ever
  reads it. A pump would then find damage the reader never logged.
- **A stream found this way has no decoded bytes to re-encode**, because ADR 3522's construction
  rests on the whole decode. So it becomes a refusal of that one stream, `DRAWN_IN_PART`.
  `settled` lifts the refusal where a photograph takes the stream off its page (the existing
  `taken_off` route). Anywhere else, the sentence refuses the conversion before anything is
  written, in place of the false "not found".
- **The pump is drained at most to the document's bound on a decoded stream.** Past that bound the
  whole decode refuses as a bound, not as damage. The window is asked only where the log holds the
  class and a content stream's whole decode refused, so a clean stream is never pumped twice.

## Left

One route is not built: writing the window's prefix as the stream, which is ADR 3522's loss applied
to the window's bytes. A prefix of a content stream is a shorter sequence of the same kind (ADR
0587), so the output would draw what the reader drew. The run rewrite (ADR 2803) needs the same
bytes to write a run back, so the two belong together.

## Tests

The photographed test passes again. `damaged_data_as_decoded::a_content_stream_only_its_window_decodes_is_refused_by_its_own_sentence`
failed first, refused by the "not found" sentence, at 2b and 4. It passes now. ADR 6357's
`pdf-archive` witness passes unchanged. Nextest over `pdf-archive-convert` and `pdf-archive`:
1 652 of 1 652.
