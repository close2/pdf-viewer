# Q1720 — Is a /ToUnicode destination past 512 bytes refused, or cut?

Source: review 2492, finding `2492-U02`; ISO 32000-2 §9.10.3; CLAUDE.md principle 3 and principle 5.
Status: **open**. It is answered when
`A1720-is-a-tounicode-destination-past-512-bytes-refused-or-cut.md` exists beside this file.

## Why it needs the owner

§9.10.3 says of a `beginbfchar` mapping that "dstString may be a string of up to 512 bytes". The
clause states the bound and says nothing about a longer string. Today the reader keeps a
destination of any length, so one map can hold gigabytes (U02). Bounding it at the clause's
figure is clear. What a longer destination *means* is a silence, and choosing how to read a
silence is a documented choice, which is the owner's under principle 5.

## Options

1. **Refuse the entry by name.** The code's text comes from §9.10.2's next method, and the report
   names the entry, as other unread entries are named today (`unread`). Nothing of a longer
   destination is kept.
2. **Keep the first 512 bytes**, cut at a UTF-16 boundary, and report the cut. Some text survives,
   but a reader cannot tell a cut destination from a whole one.
3. **Keep it whole under a per-map byte budget** (for example 16 MiB), and refuse past the budget.
   This admits files that pass the clause's figure, but the bound is ours, not the standard's.

## Recommendation

Option 1. It is the clause's own figure, and it is the treatment a malformed entry already gets.
A refusal reads as one, where a cut would read as text.

Meanwhile the tree keeps today's behaviour, and U02 stays open.
