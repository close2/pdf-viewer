# 2579 — Review 2572's three sum rows, read whole

2026-12-07, `pdf-viewer-lane6` on main at `a1a64c4d1`. Review 2572 counted [M0.5], [M1.1] and [S1.1]
broken as "the sums of the rest", and review 2575 left them unread whole. Read against ECMA-388's own
text, two of the three are not sums of ECMA-388's rows at all. Reviews 2572 and 2575 stay as written.

## The rows

| tag | section | the sentence | review 2572 | now |
|---|---|---|---|---|
| M1.1 | 8 OpenXPS Document Format | "OpenXPS Documents MUST observe all conformance requirements [M1.1] and SHOULD observe all recommendations [S1.1] of that Standard" | broken (a sum) | met |
| S1.1 | 8 OpenXPS Document Format | as M1.1 | broken (a sum) | met |
| M0.5 | 2.2 Implementation Conformance | "Any OpenXPS Document instances it creates MUST conform to this Standard [M0.5]." | broken (a sum) | broken until this round, met now |

**[M1.1] and [S1.1] bind the OPC Standard's requirements**: "that Standard" is the one the preceding
sentence names — "It is built upon the principles described in the OPC Standard" — which section 3's
normative references fix as ECMA-376 first edition (December 2006) Part 2. Its 117 `M` and 12 `S` tags
were transcribed from that text (a copy outside the tree, never committed): 74 bind what a producer
writes or both halves, 14 a consumer, 40 digital signatures (none is written), 1 neither. Each of the
74 was judged against `zip.rs`, `names.rs` and `write.rs`: 54 met, 18 not reached (no growth hint,
interleaving, ZIP64, data descriptor, core properties, thumbnail, pack URI, relationship editing or
fragment), 2 a consumer's on reading the clause ([M1.29], [M1.33]), none broken. Among the met: part
names of ASCII letters, digits, `_ . -` with no empty or dot-ended segment and no part a prefix of
another (8.1.1); every part typed by one `Default` per extension or an `Override`, none with
parameters (9.1.2); relationship Ids `R0`, `R1` … and path-absolute targets (8.3.3); local and central
headers written by one closure, version needed 2.0, made by MS-DOS, flags 0, methods 0 and 8, no
comment or extra field (Annex C, [M3.14] to [M3.19]); `[Content_Types].xml` the first item, so each
`Override` precedes its part ([S2.3]). One observation, no finding: part names are not escaped in
attribute values, which no name this writer makes needs.

**[M0.5] is the sum of every ECMA-388 producer row, and it was broken on paper until this round.**
With review 2575's rows, no producer row other than the three is broken. But review 2572's own
[M11.1] — a producer "MUST generate OpenXPS Documents that can be accurately rendered by following the
rules described in this clause" — was not met for a gradient or mesh brush under a command transform:
section 13 places a brush in its element's space, and the writer placed the list's shading through the
command's transform once more, so a pattern-filled line printed transparent (ADR 4840). Check 3 could
not see it, its reader undoing the same step, and CI's whole-page similarity passed it. Fixed here
(ADR 4840; `gradients.rs` reads the brush's numbers from the markup, `printed_check` now asks a `TEXT`
page for the original's ink). With [M11.1] met for brushes, [M0.5] is met as far as this writer's
rows reach.

## Rows this round reaches

| tag | section | before | now | where |
|---|---|---|---|---|
| M11.1 | 18 Rendering Rules | met (review 2572, findings 1-3) | met, brushes now included | `markup::in_element_space`; gradients.rs |
| M5.6 | 12.1.3 Indices Attribute | met | met | a pattern line is one run, its advances unchanged (ADR 4838) |
| S3.1 | 10.3 FixedPage Element | met | met | `ContentBox` is `/PrintClip`'s boundary on a print job (ADR 4839); print_xps_content_box.rs |
| S11.27 | 18.7.1 Small Tiles | met | met | still no tiling brush; ADR 4837 states the bound a builder owes |
