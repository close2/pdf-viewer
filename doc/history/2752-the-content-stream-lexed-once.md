# 2752 — The content stream lexed once

2026-12-10, `pdf-viewer-lane5` on branch `round-2752` (7264d6524, `main` after round 2747).
ADR 6221; 6222 to 6228 unused; Q2253 unused.

**The join (ADR 6221).** `pdf_model`'s `ContentReader` can keep, per part, what lexing found —
§7.3.4.3's `HexadecimalStrings`, the name tokens, and each stretch stepped over after a `BI` —
and hands over only the parts it read as a lexer of the part alone would: read to the end with no
issue, nothing crossing Table 31's white space between parts, every `BI` followed at once by its
image, first exact reading by object (ADR 6142's four conditions). The survey keeps it; the
hexadecimal walk takes a part where its own scan of each inline image resumes where the survey's
did, and the exemption's `read_names` takes a part's names where it stepped over no image, and
only once the report has walked the survey. Not in an encrypted document.

**The viewer's path.** Kept in a field tested once a token, it cost the interpreter +0.69 % on
ISO 32000-2's page 101 and +0.77 % on the 78-million-token page; as `ContentReader<'a, const
KEEPS_LEXING: bool = false>` it is +0.29 % and +0.03 %, the reader's own stages +0.05 %, the
rest inlining in interpreter code the change does not touch (`callgrind_interpret`,
`instructions:u`, pinned).

**Measured.** ADR 6085's thirty at part 4: 94.28 G → 83.18 G instructions (−11.8 %). All 4 385
files × 6 targets: reports byte-identical (1 188 909 lines). `kept_lexing.rs`, six tests.

**Refused.** The windowed decode taking the whole read's: the survey runs first (ADR 6085's log
order), and the window already takes the memo's decode where one is held.

**Teaching.** `how-a-page-lands-on-the-screen.md` stages 2 and 3 re-read against the reader as
it now stands: still true (the drawing reader is the default type and unchanged); stamped.

**Gates.** `final.sh` (`-p pdf-model -p pdf-archive -p pdf-archive-convert`, with fuzz, the Windows
lint and the corpus gates of both crates): fmt 0, clippy 0, bins 0, nextest 0 (5129 passed), doc 0,
fuzz 0, windows 0, `pdf-archive` corpus 0, archive_corpus 0, whole_read 0; conformance 100 on this
paragraph unwritten, then run again alone. `pdf-model`'s corpus, raster_golden and drawn_while_read
first failed for want of a `--profile gates` sandbox worker (trap 10, the script's own fault, now a
stage); re-run on the same source: corpus 0, raster_golden 0, drawn_while_read 101 — its pieces check
names `devicen.pdf`, `issue17929.pdf`, `issue18816.pdf` and `issue2391-2.pdf`, and fails on the same
four on `main` at 7264d6524 built apart. No test fails that `expected-failures-current.json` lists.

**Left, in order.** (1) The whole read's decode of streams the survey pumped. (2) `read_names`
for streams the survey never opens or that hold inline images. (3) `note_shown`'s per-string map.
