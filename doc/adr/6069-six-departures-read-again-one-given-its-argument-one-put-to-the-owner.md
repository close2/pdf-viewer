# 6069 — Six departures read again: one given its argument, one put to the owner, four kept

Session 2733. Status: **accepted**.
Context: ADR 5982 (the model: is the departed sentence still true, what would meeting it cost, is the
departure the owner's or only ours); `cargo run -q -p conformance --bin departures`; ISO 32000-2
§12.2, §12.5.2, §12.5.6.23, §12.6.4.6, §12.7.8.3.3, §12.10.2.

## Context

Principle 5 says an exclusion is revisited by argument. `departures` reads the ADR a `departed`
row's first sentence names, and §12.6.4.6's first sentence named none: its argument, ADR 1358 and
the owner's A668 (2), sat later in the note beside sentences that had gone stale (a `refuse`
default, "no menu entry or C ABI constant yet", a Q562 still asked, a date a day off A668's).

## Decision

| row | sentence departed from | still true | meeting it costs | whose | outcome |
|---|---|---|---|---|---|
| §12.6.4.6 | Table 207's "application that shall be launched" | yes | one branch of `viewer_host::policy::launched`; the cost is principle 3's | owner's (A668 (2)) | kept; first sentence names ADR 1358 and A668; stale sentences corrected to A562 and ADR 2185 |
| §12.10.2 | Table 269's `/GPTS` "eastings and northings" for a projected system | yes | deleting a branch, and the census's projected maps placed wrong | owner's (A271) | kept |
| §12.7.8.3.3 | Table 252's `/Rename` `true` | yes | `pdf_transform::update`'s `InsertPages` brought below `ViewState::save`, new fields and widgets, a renaming choice | ours (ADRs 1070, 1239, 2154) | kept; one cost has fallen, two are unbuilt |
| §12.2 | Table 147's `/HideMenubar` | yes, but ADR 1145's premise is not | a few lines per window to hide the command menus and keep the levels' | the owner's to weigh against review 2392 Q10 | Q2234 |
| §12.5.2 | "a PDF writer shall include an appearance dictionary" | yes | a face covering everything a person can type, a stack decision; the owed `/DA` fallback is the cheaper half | ours (ADR 0304) | kept; the fallback is next |
| §12.5.6.23 | "remove all traces" for two refusals | yes | an integer reconstruction in the JPEG 2000 decoder past 24 bits; a reading for a two-input program | A668 (3) orders the first ended; the second ours (ADR 2528) | kept, the first owed |

ADR 1145 said `/HideMenubar` named the restrictions menu because the bar held nothing else. Since
ADR 4140 both bars open with the command menus. Obeying the flag for those and keeping the levels is
the narrowest departure principle 3 allows, but it reverses an audit finding's remedy whenever a
document asks, so it is the owner's: `doc/questions/Q2234`.

## Consequences

- No row changes status; no code or test changes, because no behaviour changed. Each note gains
  one sentence saying what was read and what meeting it costs.
- §12.6.4.6's first sentence now names its argument, so `departures` lists ADR 1358's readers.
- Next: §12.5.2's `/DA` fallback (ADR 2548 section 2), then Q2234's answer, then §12.7.8.3.3's
  page written by the save.
