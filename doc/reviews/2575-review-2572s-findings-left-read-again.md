# 2575 — Review 2572's findings left, read again against ECMA-388

2026-12-07, `pdf-viewer-lane5` on main at `24212c55f`. Review 2572 left findings 6 to 11 of `print-job`'s
XPS writer. Each was read against its clause before any code, and two readings changed: Table 18–1
sets no count of dash-gap segments, and \[S10.17] binds what a core properties part says, not that
one exists. Review 2572 stays as written; this table restates its rows that moved.

## The findings

6. **Dashes** ([S11.8], [M11.5]): Table 18–1's dash-gap row reads "No preset limit"; the 1 000
   beside it is the fixed documents' row. A dash, gap or phase past ±10¹² once divided by the width
   is now `PastTheLimits`, the oracle's region (ADR 4805).
7. **The empty ticket** ([S10.4], [S10.6]): section 17.1's rules bind an interleaved package, and
   section 17.1.2 calls ordering whole parts for a streaming consumer interleaving, which ADR 4785
   does. One empty ticket is now related by the document and by each page with no ticket of its own
   (ADR 4806).
8. **`ContentBox`** ([S3.1]): every page states it, the content clip within the page, the default
   where the clip covers it (ADR 4807).
9. **Core properties** ([S10.17]): not reached; no part is written, and the job is given no metadata
   to state (ADR 4808).
10. **Zero-length segments** ([S4.1]): no geometry states one (ADR 4809).
11. **Part names**: `.odttf` on a CFF font is \[O2.22]'s arbitrary extension, \[S2.20] naming
    TrueType's alone, so it is no departure; the resources' prefix was one, and fonts and images are
    now under `/Documents/1/Resources/` (ADR 4811).

Findings 1 to 3 are printed in CI's `print-windows` loop by `rendering-rules.pdf`, read mark by mark
at 600 dpi by `printed_rules` (ADR 4810).

## The rows that moved

| tag | section | review 2572 | now | where, test, or why |
|---|---|---|---|---|
| S11.8 | 18.2 Implementation Limits | (filed under consumers) | met | dashes in thicknesses within ±10¹², else the oracle's region; `classify::dashes_representable`; rendering_rules.rs |
| S10.4 | 17.1 Interleaving Optimizations | broken | met | the document and each page without its own ticket relate the empty ticket, written before the document; package_parts.rs |
| S10.6 | 17.1.1 Empty PrintTicket | broken | met | one part, `/Documents/1/Metadata/Empty_PT.xml`; package_parts.rs |
| S3.1 | 10.3 FixedPage Element | broken | met | `write::content_box`; package_parts.rs |
| M3.11 | 10.3.2 ContentBox Attribute | not reached | met | origin clamped to the page, a box admitting nothing written as the default |
| M3.12 | 10.3.2 ContentBox Attribute | not reached | met | as M3.11 |
| M3.13 | 10.3.2 ContentBox Attribute | not reached | met | extent is the far edge (at most the page's) less the origin, in double precision |
| M3.14 | 10.3.2 ContentBox Attribute | not reached | met | as M3.13 |
| S3.3 | 10.3.2 ContentBox Attribute | not reached | not reached | binds a consumer's handling of an invalid box; none is written |
| S10.17 | 17.3 Core Properties | broken | not reached | binds a core properties part's content; none is written (ADR 4808) |
| S4.1 | 11.2.2.1 PathFigure Element | broken | met | `markup::path_data` writes no segment of no length in any geometry; rendering_rules.rs |
| S2.20 | 9.1.7.3 Embedded Font Obfuscation | broken (deliberate) | not reached | the writer's fonts are CFF; the extension is \[O2.22]'s |
| S2.27 | 9.2 Part Naming Recommendations | broken (deliberate) | met | `/Documents/1/Resources/Fonts/` and `.../Images/`; package_parts.rs |
| S2.32 | 9.2 Part Naming Recommendations | met | met | and the empty ticket under `/Documents/1/Metadata/` |
| S10.3 | 17.1 Interleaving Optimizations | met | met | and the document's ticket relationship before the document |

**Counts** over review 2572's 252 producer rows: S10.4, S10.6, S3.1, S4.1 and S2.27 move from
broken to met, M3.11 to M3.14 from not reached to met, and S10.17 and S2.20 from broken to not
reached — 111 met, 5 broken (\[M11.1] and \[S10.2], counted broken there and fixed there, and the
three sums \[M0.5], \[M1.1] and \[S1.1], read whole by no round since) and 136 not reached. S11.8
stays where review 2572 filed it, under consumers.
