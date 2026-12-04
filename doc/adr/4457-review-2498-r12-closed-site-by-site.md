# 4457 — Review 2498's R12, closed site by site

Session 2524. Status: **accepted**. Context: the owner's `doc/questions/A1743`, review 2498's R12
and its fifteen findings, A1744 (no numeric node allowance on the field tree), rounds 2494 and 2515.

**The decision.** Each of R12's sites takes the construction that bounds its shape best, and only
the amplification of decoded text takes an allowance:

| finding | site | construction | ADR |
|---|---|---|---|
| 2491-Q05, Q06, 2496-B02, 2497-D01 | `/Order`, `/VE`, FDF `/Fields`, structure destination | `Walk` (round 2515) | 4395 |
| 2493-Y06 | the in-place DCT route | round 2494 | — |
| 2496-B05 | `/Opt` and `/V` decoded | `DisplayedText` allowance; list box rows capped | 4455 |
| 2496-B06 | `form::selected` | index by label (R08) | 4456 |
| 2496-B09 | the field table | memo in `Document::derived` (R07), and a widget-to-field index | 4458 |
| 2496-B11 | `popup::popups` | set and index (R08) | 4456 |
| 2497-D02 | structure children | a reference already reached is passed over unresolved | 4461 |
| 2497-D03 | `Pages::new` | memo in `Document::derived` (R07) | 4459 |
| 2497-D06 | outline and thread titles | `DisplayedText`; a thread read once | 4455 |
| 2497-D08 (time) | the role map | memo per type, the root map resolved once (R07) | 4462 |
| 2497-D09 | page-scoped structure questions | one walk per document, indexed by page (R07); sets (R08) | 4462, 4456 |
| 2497-D11 (time) | the section on every turn | outline sections resolved once, kept in `Open` | 4460 |

**A1744 holds.** The field table's downward walk keeps no numeric node allowance; B05 bounds the
text an option decodes to, not the fields, and B09 memoises the walk rather than bounding it.

**What stays elsewhere.** D08's and D11's copies of an indirect map at each lookup are review
2498's R04, shared dictionaries, which round 2518 builds.

**Costs.** Three memos beside a document, each a function of its bytes (ADR 2448).
