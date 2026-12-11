# 6357 — A part pumped through a window logs its damage as a whole decode does

Session 2769. Status: **implemented**. Context: `crates/pdf-model/src/content/reader.rs`
(`log_issues`, `pumped_class`), `crates/pdf-model/src/content/run.rs` (the nested run),
`crates/pdf-syntax/src/document/decoding.rs` (`Document::chain_over`); ADR 3477 (the log is the
file's), ADR 3541 (a reader's repairs logged as it is dropped), ADR 3505 (a bound is not damage),
ADR 6133 (a report the same whatever read first), ADR 6325 (which handed this on), ADR 0587
(`ASCII85Decode`'s two routes).

## What the reader's log owes

ADR 3541 puts a page's content reader on the document's one channel so that a viewer drawing the
page is not silent about what it repaired. A whole decode, `Document::chain_over`, logs
`syntax/stream-data-damaged` at the file where a filter stops short of its data's end and
`syntax/stream-data-undecodable` where a filter refuses the data; the classes say what was read
instead, "the prefix they decoded" and "having none". A window's pump is a decoder too, but it
holds no document and logs neither, while `log_issues` left a damaged part "to the decoder". So a
viewer drawing a page whose Flate part is cut logged no damage class, though the page's report
named the damage, and the same was true of a form, pattern, glyph or appearance whose decode the
memo declines and a window reads.

ISO 32000-2 §7.4 asks nothing of a log; the classes are this reader's account of what it read in
place of the file's data, and a pumped part is read in place of its data exactly as a whole decode
reads it. The comment was wrong, not the route's silence right: the pumped route owes the class.

## Decision

- **A pumped part's damage is logged under `pdf_syntax`'s own class, at `Site::WholeFile`**, the
  whole decode's class and site: by `log_issues` for a page's `/Contents` (as its issues are taken,
  and as the reader is dropped), for an issue of a part whose source is the pump; and by the
  interpreter's nested run for one of §7.8.2's other four, whose reader logs nothing itself. A part
  decoded whole is still logged by its decoder alone, since this reader's `Undecodable` holds both
  the file's refusal and a bound of ours (ADR 3505).
- **The class follows the issue the reader raised**, which is the page's report: a prefix came out,
  damaged; nothing did, undecodable. That is the whole decode's class but in two cases, whose page
  reports already differed: an `ASCII85Decode` group the grammar refuses, which a whole decode
  refuses and a window draws the prefix of (ADR 0587); and a damaged decode with nothing in it that
  a whole decode keeps as an empty prefix rather than refusing (`ASCIIHexDecode` or `ASCII85Decode`
  cut before a whole byte, raw deflate that decodes to nothing). Each route logs what it reported.
- **The whole read keeps its decode of a damaged part** (ADR 6325): in the two cases above it is
  what logs the whole decode's class, so it is not redundant in general.

The regenerated widget's stored stream needs nothing: its splice decodes it whole, and that decode
logs it.

## Consequences

The survey's reading of a damaged part now logs its class too, and the whole read logs its own over
the same part. Where they agree, the log keeps one site and no report changes; where they differ, a
report holds both. Every examination that reads the log walks the survey before the whole read
(ADR 6085's log order), so a report stays a function of the file (ADR 6133). Over all 4 385 files
of both corpora at all six targets the reports are byte-for-byte the same before and after, with
ADR 6358's change in both (1 188 909 lines): no corpus part is read by the two routes into different
classes.

## Measured on the viewer's path

The reader that draws is `ContentReader<'_, false>` (ADR 6221), and nothing here runs a token: the
logging runs once an issue is raised, and a clean page raises none. Counted as ADR 6221 counted,
`callgrind_interpret` under `perf stat -e instructions:u`, pinned, LTO off, sixteen codegen units,
at least two runs each: ISO 32000-2's page 101 (fifty times) 1 418.3 M → 1 417.4 M (−0.06 %), the owner's
`demo_heavy_engineering_A1.pdf` page 1 74.655 G → 74.637 G (−0.02 %), `issue19971.pdf` page 1
23.498 M → 23.501 M (+0.02 %), `tracemonkey.pdf` page 1 32.209 M → 32.211 M (+0.01 %): where the
compiler places the code, not work done.

## Tests

`crates/pdf-model/tests/damaged_content_streams.rs`: a page's Flate part cut in half, drawn, logs
`syntax/stream-data-damaged` at the file, and one nothing comes out of logs
`syntax/stream-data-undecodable`, each equal to a whole decode's log of the same part; an appearance
stream read through a window logs its damage as a whole decode does. Both failed first, the log
empty. `pdf-archive`'s `a_damaged_part_the_survey_read_is_decoded_again_for_the_log_and_a_clean_one_is_not`
is round 2765's witness, now asserting that the window's reading logs the damage, which failed
first, and that the whole read adds nothing to it.
