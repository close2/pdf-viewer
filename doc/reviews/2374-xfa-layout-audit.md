# 2374 — XFA's dynamic half, the layout asked for and the merge that exists, against XFA 3.3

Round 2374, read-only, on main at `82fb721b5`, worked in the worktree `pdf-viewer-audit5`. Its brief
asked for an audit of the dynamic half built since review 2318: data binding, `occur` and instance
creation, subform layout, content areas and pagination, `keep`, widows and orphans, text measurement,
the authoring line, and the generated-page statement. XFA 3.3 is cited by its printed page and
paraphrased. The findings are in [`2374-xfa-layout-audit/findings.json`](2374-xfa-layout-audit/findings.json),
in 2038's schema: 6 findings, none high, 3 medium and 3 low. Nothing was fixed, and no `cargo`
command ran.

## What exists to audit

**Nothing of the layout processor exists on main, and nothing XFA has been built since review 2318.**
`git log` on `crates/pdf-model/src/xfa*` ends at round 2304's merge (`eb4f0f5c5`, ADR 3917), which
2318 audited. No crate or module reads a `contentArea`, a `breakBefore`, an overflow leader, `keep`,
`widows`, `orphans` or a `layout` attribute. `doc/todo/78` §3 says so ("no `draw`, no geometry, no
`para`, `font`, `border` or `margin` is read"), and the crate it plans, `xfa-layout`, does not exist.
So this round can file no finding against:

- subform layout (`position`, `tb`, `lr-tb`, `rl-tb`, `row`, `table`),
- content-area overflow and pagination (`pageSet`, `pageArea` `occur`, breaks, leaders and trailers),
- `keep`, widows and orphans, or
- text measurement.

Each is a §4 row of `doc/todo/78` that is still unbuilt.

**The authoring line holds, and does so by construction.** No page is generated, so no mark exists to
trace to a template. **The generated-page statement does not apply yet.** For every `/NeedsRendering`
document, `viewer_core::notes::xfa_form` says that this program does not generate the form's pages,
which §K.1 permits, and that the pages shown are the file's own. That agrees with what the tree does.
Once a layout lands, the sentence must change to say the pages are generated, and so must §5's
sentence about scripts that did not run. Both belong to the layout's own round and are not findings
here.

What remained in scope is the dynamic half's binding: the merge, read against chapters 3, 4 and 9 for
what 2318 did not file.

## The merge, beyond 2318

- **Data references** (pages 114–115, 199–200). A `dataRef` binds a node of any kind, where page 199
  says "the appropriate type" (**L01**). A bare name is read as `$.`, but page 114 makes an
  unqualified reference search upward through the ancestors and their siblings. An unresolved
  reference leaves the container unbound without a word (**L02**).
- **Declined out loud.** Step 3's attribute match (page 202) and page 199's creation of an absent
  node are both owed in §4a. Both are reached silently, although the module and ADR 3917 promise a
  `Declined` entry (**L03**). 2318-X05 covers the same contract for `mergeMode`, the config and
  further records.
- **The sibling match.** It is built, and §4a lists it as owed. The code labels it an ancestor match
  (Example 4.54, page 187). The ranking agrees with page 185, but nothing tests it (**L04**).
- **Data without a record** is merged as an empty merge, which drops global data that page 176
  binds (**L05**).
- **`presence`.** Page 68 makes it inherited, which the Form DOM does not carry. An inactive
  container's `initialize` is counted among the scripts that "did not run" (**L06**).

These hold as read:

- `occur`'s use in an empty merge (page 345) and with data (pages 341–344), and the `min` and `max`
  boundary in `instance`;
- page 349's rule that a reference may share a node only up to `min`;
- the choice set's single member in an empty merge (page 349);
- the ordered set as a nameless subform;
- the short and long formats of exclusion groups (pages 196–197);
- the exclusion of master pages from binding (page 194);
- the `occur` elements the grammar allows (`subform`, `subformSet`, `pageArea`, `pageSet`, `proto`):
  the merge repeats only the first two, and the other three are the layout's.

## Fix groups, in order

1. **G1-merge-data-references** (L01, L02): `resolve` and the `dataRef` branch of `find`. This group
   comes after 2318's G1 (X01, X05, X06), which rewrites the same search.
2. **G2-merge-declines** (L03): two new `Declined` reasons. It is close to 2318-X05 and can share
   that round.
3. **G3-merge-readings** (L04, L05, L06): the `Sibling` label and Example 4.54's test, a record that
   is optional, and the effective presence.

## Not filed again

- 2318-X01 to X18 in full. L03 stands beside X05 and does not repeat it.
- 2318-X04 and X12 cover `occur`'s defaults and `Template::dynamic`'s use of a `pageArea`'s `occur`.
- 2318-X06 covers the choice set's width-first search, and X08 a mixed-content value's text. This
  round also saw that `is_group` does not apply page 141's rule. Under that rule an element inside a
  data value (Example 4.16's `date`) is a value, even where it holds only elements. It reaches the
  merge only through a `dataRef` into such a value, so it is left to X08's fix.

## Not read

- **Inferred indexes for unqualified references** (pages 115–118), and whether they apply to a
  `dataRef`.
- **The template's grammar beyond the containers**, because the merge does not read it.
- **The XFA script engines**, `xfa-barcode`, and the static half's writer and pictures, which 2318
  read.
- **No corpus file was opened.** The six held forms cannot reach L01, L02 or L05's shapes, and the
  findings rest on the text (A865).
