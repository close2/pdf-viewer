# 4278 — The positioned layout, and the host's text

Session 2460. Status: **accepted**. Context: ADR 4277 (`xfa-form`), `doc/questions/A1607`,
`doc/todo/78` section 4. It reads XFA 3.3 (pages 36–37, 49–52, 264–268, 274–279, 288–289 and the
template reference) and moves no ISO 32000-2 ledger row.

## What is built

`xfa_form::layout::lay_out(template, form, metrics)` lays out the merged Form DOM's first page as
XFA 3.3's positioned layout places it, into `Layout { pages, declined, warned }`: each page a list of
nodes in the order page 288 adds them to the Layout DOM (the `pageArea`, its background, the first
`contentArea`, the root subform and its content), each node a copy of a container, a `draw`, a page
area or a content area, with its nominal extent, its nominal content region, whether it is drawn,
and its text as one `TextRun` a line. The rules and their pages are in the module's comment and a test
each in `layout/tests.rs`; the template's reading of what they need (`template::geometry`: the box
model, the font, the `draw`s and `contentArea`s as members in document order) is read in the same
pass as the rest of the template, because the packet's tree is dropped after it (ADR 4107).

## The choices, each a choice

- **Points, from the page's top-left, y down.** Page 37 fixes the units and page 267 the origin and
  the direction; the unit of the tree is a choice, and the point is the one every host converts from
  without a factor of its own. The conversion to ISO 32000-2's user space, y up, is the host's.
- **The host measures; the tree names the font.** `TextMetrics` asks two things — a run's advance and
  a line's reach above and below the baseline — because page 52's height and page 278's width need
  nothing more until `para` is read. Each `TextRun` carries the `Font` the template names, so that a
  host draws with the face it measured with.
- **A line's height is its ascent and descent.** Page 52 sums the lines' heights and the leading
  between them; no `para` is read yet, so the leading is zero, and `para`'s `lineHeight` is the text
  slice's.
- **What is not built is declined by name, never approximated.** A flowing container (page 279) —
  and so a dynamic form's root subform, which flows — has its members declined rather than placed by
  offsets page 280 says a flowed layout ignores. A line wider than a container that may not grow is
  declined rather than broken by a rule (page 56) this layout has not read. A form with no page area
  makes no page.
- **One content area.** Page 288 copies into the Layout DOM the content area it is filling; the
  others of the page area receive content only when the first is full, which is the flowed slices'.
- **A budget.** `MAX_LAYOUT_NODES`, four times the merge's own bound, because a repeated subform's
  `draw`s are placed once per instance (principle 3); `LayoutError::TooLarge` past it.

## What it does not decide

Where the tree goes: its conversion into `pdf-render`'s display list is our crates' (A1607), and
nothing on the launch path calls `lay_out` yet. Its launch-path measurement runs on the conversion
when that slice lands: page one of the smallest and of the largest real form of `doc/todo/78` section
2's sample, timed with the merge and the layout before it, beside ADR 4099's figures for the merge
alone.
