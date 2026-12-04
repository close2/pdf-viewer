# 4435 — A /ToUnicode destination past 512 bytes is refused

Session 2521. Status: **accepted**, built. Context: review 2492-U02; `doc/questions/A1720`; ISO
32000-2 §9.10.3, §9.10.2.

## Context

§9.10.3 bounds every destination twice: after `beginbfchar` "dstString may be a string of up to
512 bytes", and after `beginbfrange` "\[t]he value of dstString can be a string of up to 512 bytes".
It says nothing of a longer one. The reader kept a destination of any length, and a sequence range
copies its destination once per code, so one map could hold gigabytes (U02). The owner chose to
refuse rather than cut (A1720, option 1).

## Decision

1. `pdf_font::tounicode::MAX_DESTINATION_BYTES` is 512. A `beginbfchar` destination, a
   `beginbfrange` array element and a `beginbfrange` sequence destination longer than it is refused
   whole: nothing of it is kept, the map is marked damaged, and `ToUnicode::unread` names the entry by
   its operator, its source codes and the destination's length (not its bytes, so the report stays
   as short as the bound).
2. The code it would have mapped is not stated by the map, so `states` answers false and §9.10.2's
   next method answers it, as for every other unread entry.

## Consequences

A destination of exactly 512 bytes is read. A sequence range's per-code copies are now bounded by
256 × 512 bytes. The refusal reads as a refusal in a report; a cut would have read as text.
