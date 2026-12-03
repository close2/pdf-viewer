# 4344 — `NeedAppearances` is read once per document

Session 2506. Status: **accepted**, built. Context: ADR 4341 point 5 (the launch regate of this
round); ADR 2448 (a field's inherited entries kept beside the document); `appearance::regenerates`.

## Context

`appearance::regenerates` decides whether a widget's stored stream is laid out again (§12.7.4.3 by
way of Table 224's `/NeedAppearances`). It is asked of every widget with a stored appearance on
every page. For a value the file itself states, its first question was the flag, and reading the flag
copied the catalog and the form dictionary, `/Fields` and `/DR` included. On `opt_demo.pdf`'s first
frame that was about 13.7 thousand instructions a widget under callgrind, nine widgets, for one
answer that is a function of the bytes. The launch regate of this round found the first frame
1.4 thousand over its band after ADR 4341's own costs were removed. A band is never widened, so
this repetition was the next cost to remove.

## Decision

The flag is kept beside the document in `Document::derived`, as ADR 2448 keeps a field's
inherited entries. `need_appearances` is a `OnceLock<bool>` set by the first widget that asks.
The document is immutable, so the memo cannot go stale. A malformed `/AcroForm` is recorded as
`FIELD_ENTRY_UNUSABLE` once rather than once per widget, which the repair log deduplicates anyway.

## Consequences

On `opt_demo.pdf` the callgrind count of `callgrind_interpret` fell from 6 886.2 thousand (this
round's base) to 6 805.3. The launch gate's `frame_kinstructions` was 3305.1 at the regate and
3184.4 before this ADR, and is now 3141.1, inside its band of 3118 .. 3183. The band does not
move: `doc/checks/launch-path.toml` moves a band for a figure that has left it, and this one has
not. Every other row's first frame read the same as before this ADR or lower.
