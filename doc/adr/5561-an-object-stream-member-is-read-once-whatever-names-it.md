# 5561 — An object stream member is read once, whatever names it

Session 2669. Status: **accepted** and **built**. Context: ISO 32000-2 §7.5.7 (Table 16 and the
header's pairs), CLAUDE.md principle 3's budgets; review 2490 finding N03; ADRs 0366, 3250, 3950.
Code: `crates/pdf-syntax/src/document/object_streams.rs` (`Document::expand_object_stream`'s member
loop). Test: `pdf-syntax`
`object_stream_repeated_offsets::a_member_named_by_many_pairs_is_read_once_and_the_rest_are_lost`.

## Context

Expanding an object stream found each member's stated end — the next offset in increasing order,
ADR 0366 — by a linear search from the start of the sorted offsets, and parsed every pair's bytes
even where an earlier pair had named the same offset. A header of N pairs cost N² comparisons, and N
pairs at one offset parsed one member N times and kept N deep copies in the expanded map for the
document's life. N is bounded only by the table's entry limit (2²³), the header deflates to
kilobytes, and an object stream holding the catalog or the page tree is expanded on the launch path.

## Decision

1. **The stated end is found by binary search** (`partition_point` over the sorted offsets), so a
   header costs N log N comparisons. The end each member gets is the same as before.
2. **A second pair at an offset already read is an object lost to damage.** §7.5.7 says the offsets
   "shall be in increasing order"; two pairs at one offset are one member named twice, which
   `object_stream_pairs` already flags as header damage. The first pair in header order keeps the
   member — nothing in the file says which number the producer meant, and the first is the one a
   reader meets first — and the others are recorded in `objects_lost_to_damage` with
   `OBJECT_STREAM_MEMBER_LOST`, as a member the stream does not carry is, rather than parsed again.
   Distinct offsets out of order are still read, each up to the next offset in sorted order; only
   a repeated offset is refused.

## Consequences

- One member is parsed at most once per expansion, and the cost of a header is N log N.
- A damaged file whose header repeats an offset loses the repeated numbers' objects, said by the
  same report as every other object lost to an object stream's damage.
