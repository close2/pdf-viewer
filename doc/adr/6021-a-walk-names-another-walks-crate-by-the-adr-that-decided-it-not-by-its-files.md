# 6021 — A walk names another walk's crate by the ADR that decided it, not by its files

Status: **accepted**. Review 2321 (G6-glyph); ADRs 5966, 5997; `doc/questions/A2193`.

## Context

ADR 5997 makes a stage's Maintenance note name every file a claim in the stage rests on, so that the
stamp hashes it. Re-reading the glyph walk found two sentences of stage 4 that point past the walk's
subject into the PDF/A crates. ADR 2146 has the converter write the widths the viewer lays a standard
font out by, and `LoadedFont::program_advance` is read by `pdf-archive`'s check and by
`pdf-archive-convert`'s remedies. The first sentence named `pdf-transform`, which no longer holds the
code. Naming the files that now do — `pdf-archive-convert/src/fonts.rs`, `rewrite/values.rs`,
`pdf-archive/src/table/fonts.rs` — would tie the glyph walk's stage 4 to the lane that changes the
converter every round. Each of its merges would then owe a re-read of a stage about glyph widths.
That is why the PDF/A walk itself is not yet stamped.

## Decision

1. **A sentence about what another walk's crate does with a value is stated as the ADR that decided
   it.** It names the crate and the walk that follows it there, and makes no claim about a function
   or a file inside that crate.
2. **The stage's note names no file of that crate.** The note says so and cites this record, so the
   omission is visible where the files are listed.
3. **The decision belongs to the walk that owns the subject.** When the PDF/A walk is stamped, its
   notes name those files, and a change to them is that walk's re-read.

## Consequences

The glyph walk's stage 4 stays stable across the converter's rounds. The cost is that a change to the
converter which breaks ADR 2146's decision would not fail the glyph walk's stamp. It would break the
ADR, and the PDF/A walk's stamp once that walk is stamped. Until then, the PDF/A walk's re-read is
where such a change is caught.
