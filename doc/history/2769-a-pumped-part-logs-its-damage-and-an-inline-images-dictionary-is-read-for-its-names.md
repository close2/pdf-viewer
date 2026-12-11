# 2769 — A pumped part logs its damage as a whole decode does, and an inline image's dictionary is read for its names

2026-12-11, `pdf-viewer-lane5` on branch `round-2769` (f61e1c2b9, `main` after round 2765).
ADRs 6357 and 6358; 6359 to 6364 unused; Q2270 unused.

**The pumped route's damage class (ADR 6357).** A whole decode (`Document::chain_over`) logs
`syntax/stream-data-damaged` or `-undecodable` at the file; a window's pump holds no document and
logged neither, while `log_issues` left the damage "to the decoder". So a viewer drawing a cut Flate
part, or a form, pattern, glyph or appearance a window reads, logged no class. Now `log_issues` logs
a pumped part's `Damaged` or `Undecodable` under `pdf_syntax`'s class at `Site::WholeFile`, and
`run_nested` does for a nested reader through `ContentReader::pumped_class`. The class follows the
page's report: the whole decode's, but where the reports already differed (an `ASCII85Decode` group
the grammar refuses, ADR 0587; an empty damaged prefix), and there the whole read's decode logs its
own. Both new tests (a cut part, a refused part, a windowed appearance) and round 2765's witness
failed first, the log empty. Viewer path, `callgrind_interpret` pinned: page 101 −0.06 %, the heavy
page −0.02 %, `issue19971.pdf` +0.02 %, `tracemonkey.pdf` +0.01 %.

**`read_names` for streams with inline images (ADR 6358).** A census over the thirty at part 4:
4 791 calls took the survey's lexing, 11 lexed 171.9 MB where the survey stepped over 201 images
(160.7 MB image data, nearly all `447403.pdf`), 163 lexed 3.9 MB the survey holds no lexing of. The
first is built: the stream takes the survey's names and `image_dictionary_names` reads only the
stretches it stepped over, each to `ID` and then `inline_image::scan`, lexing the stream whole where
a scan resumes elsewhere than the survey did. The second is left as measured. Thirty at PDF/A-4,
pinned, three runs: **80.37 G → 80.04 G instructions (−0.41 %)**, memo misses 9 329 both; 4 385
files × 6 targets byte-identical (1 188 909 lines), ADR 6357 in both. The new test reads a `/CS`
naming a resource after the survey and with none; planted without the dictionaries' names, it
fails. Stages re-read whole, still true, stamped: pdfa 2, page 2 and 3, text 1, 2 and the whole
walk. Ledger: no row touched. Owner audit files: none edited.

**Gates.** One `final.sh` over `-p pdf-model -p pdf-archive`, stamps equal (`b05c0aea5c70d5b7`):
fmt 0, clippy 0, bins 0, windows 0, nextest 0 (3 986 passed, 28 skipped; audit-diff failed 0,
expected 0), doc 0, gates_bins 0, the model corpus 0, raster_golden 0, drawn_while_read 0, corpus 0,
archive_corpus 0. Conformance 100, 535 of 537: this paragraph, then unwritten, and `hostile_shapes`'s
`a_body_past_its_processor_time_is_named`, a 400 ms spin timed by the wall read as under 50 ms of
processor under load, as in 2678, 2701 and 2732. Re-run with this paragraph: 536 of 537, the spin
passing (and 3 of 3 alone), the other this record's 41st line; at 40 lines, 537 of 537, 0.

**Left, in order.** (1) ADR 6326's row with the converter's answer. (2) `note_shown`'s per-string
map. (3) `pdf_model::xmp`'s "states no encoding" (ADR 1004). (4) `read_names` where the survey holds
no lexing (3.9 MB, measured). (5) A damaged pumped part's lexing handed over where the routes agree.
