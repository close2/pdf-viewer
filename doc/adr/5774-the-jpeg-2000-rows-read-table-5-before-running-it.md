# 5774 — The JPEG 2000 rows read Table 5 before running it, and the validator's cost has a command

Session 2696. Status: **accepted**.
Context: `CLAUDE.md` principle 2; ISO 32000-2 §7.4 Table 5; ISO 19005-2 section 6.2.8.3, ISO 19005-4
section 6.2.7.3; ADR 3477 (the log read whole).

## Context

Nothing had timed the validator over a population. `examples/cost.rs` prices one file; which files
are worth pricing was unknown.

## Decision

1. **`examples/corpus_cost.rs` is the method**: `cargo run --release -p pdf-archive --example
   corpus_cost -- [--threads N] [--top N] doc/veraPDF-corpus doc/corpora`. Per file it times opening,
   and at each of the six targets the object population, the content survey and every implemented
   predicate; the version survey once per file. It prints a line per file, the dearest files and
   the total by stage. One thread is the reading to quote; more threads find the files.
2. **The first reading** (3395 files, 8 threads): 972 s of checking. The six JPEG 2000 rows of
   section 6.2.8.3 cost 65–68 s each, 398 s in all — the same work six times. `for_each_jpeg2000`
   called `Document::image_stream` on every stream to learn whether its chain ended in `JPXDecode`,
   and `image_stream` runs every filter before the codec. So every content stream, font program and
   image was decoded six times. The memo it shares with `decoded_stream_data` does not keep them all.
3. **The fix asks `Document::image_codec` first**, which reads Table 5's `/Filter` and decodes
   nothing. A stream not ending in `JPXDecode` is passed over exactly as before. The repair log
   loses nothing: `Examination::read_whole` decodes every stream once for the rows that read it.
4. **After**: 308 s of checking at 8 threads (wall 122 s → 44 s); single-threaded over the five
   dearest files, 125.0 s → 46.5 s. The JPEG 2000 rows left the dearest thirty.

## Consequences

What dominates now is shared work done once: the content survey, `read_whole` (charged to
`file-structure/no-encryption`, the first row to read the log), the hexadecimal spans and the
version survey. The dearest file left, `govdocs1-error-pdfs/error_set_1/499039.pdf`, spends 3 s in
the version survey; a later round reads that walk with a profile.
