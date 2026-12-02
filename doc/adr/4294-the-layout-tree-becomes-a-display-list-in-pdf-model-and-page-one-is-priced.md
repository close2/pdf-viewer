# 4294 — The layout tree becomes a display list in `pdf_model::xfa`, and page one is priced

Session 2463. Status: **accepted**. Context: `doc/questions/A1607` ("converting the tree to our display
list stays in our crates"; "measure the conversion pass on the launch path"), ADRs 4277 and 4278 (the
crate and its positioned layout), ADR 4293 (the host's fonts), ADRs 4099, 4119 and 4120 (the read and
merge priced and kept off the launch path), `doc/todo/78` sections 4b and 6. It moves no ledger row.

## Where the conversion lives, and why

`pdf_model::xfa::generated`: `display_list(page, fonts)` converts one laid-out page, `generated(layout,
fonts)` the first page with everything said on the way, and `page_one(document)` reads, merges, lays out
and converts. Not `xfa-form`, which names no PDF type (ADR 4277), and not `pdf-render`, which is the
display list and depends on nothing that reads a document. `pdf-model` already holds both ends — it
depends on `xfa-form`, `pdf-font` and `pdf-render`, and it is where the static half's appearances are
built from `/DR` — so the conversion adds no edge to the crate graph. `merged_with_template` is public
beside `merged`, because the layout reads the template the Form DOM came from.

What each node becomes, in page 288's order: the page area is the list's page, its `medium`'s size
(ADR 4293), and a page with none is `Unconverted::NoSize`; content areas, containers and `draw`s are
boxes as the layout placed them and mark nothing yet (their borders and fills are the drawing slice's);
a text run is its glyphs, each the outline of the face the layout measured it with, advanced by the
width it was measured by, its baseline turned from XFA's y-down page (page 267) into user space's y-up,
filled in the font's colour; an `invisible` object is placed and not drawn (page 732). The tests derive
every position from XFA 3.3's pages and §9.2.4's widths.

The layout now asks the host for a font only where text is set in it. Before, every container's line
was measured, so each empty field loaded the face its font names: on `xfa_bug1716047` that was 20 ms of
every layout, measured, for faces nothing was set in.

## How the generated page is switched on, and what decides it

Not yet, and nothing on the launch path calls `page_one`. A `/NeedsRendering` document keeps showing the
page its producer wrote for processors that decline (CLAUDE.md's XFA amendment, A639). The switch is a
**per-document decision on what the generated page says of itself**: the window shows the generated page
one in place of the producer's only where `Generated` reports nothing declined, nothing undrawn and no
character unset — a page this program generated whole — and otherwise keeps the producer's page and says
which construction held it back. Unsupplied typefaces do not hold it back, because page 58 permits the
substitute, and they are said. The decision only becomes meaningful once every construction the page
holds is either drawn or declined by name: the drawing slice (borders, fills, captions, widgets) must
decline what it does not draw, as the layout does now, before the switch is wired. The round that wires
it puts the read and merge beside the device's bring-up sharing the open's document (ADR 4120's plan),
retakes the `xfa_filled_imm1344e` row's memory band with them, and says at script level `off` that the
form's scripts did not run (`doc/todo/78` section 5).

## Page one's figures

`crates/pdf-model/examples/xfa_page_one_cost.rs`, release build, warm (the file read first), 2026-12-02,
fifteen runs a stage after a first; *first* is the process's first run, which pays the faces' loads and
is what a launch pays. Sitting two, at a load average of 21 to 26 on 32 processors (a first sitting at
the same load read every *first* one to four times higher):

| document | merge ms, first / median | layout ms, first / median | conversion ms, first / median | glyphs | text in all `draw`s |
|---|---|---|---|---|---|
| `xfa_bug1716047` (smallest) | 1.36 / 0.81 | 11.53 / 0.71 | 0.17 / 0.009 | 71 | 664 |
| `xfa_filled_imm1344e` | 33.45 / 31.05 | 3.07 / 0.60 | 0.46 / 0.014 | 103 | 5 072 |
| `xfa_issue13679` | 25.20 / 36.88 | 0.39 / 0.03 | 0.005 / 0.000 | 0 | 3 067 |
| `xfa_bug1718740` | 34.66 / 27.48 | 0.74 / 0.08 | 0.004 / 0.000 | 0 | 3 423 |
| `xfa_dhl_shipment` (largest) | 81.97 / 72.16 | 0.67 / 0.06 | 0.005 / 0.000 | 0 | 27 593 |

Beside ADR 4099's merge alone, warm, on 2026-11-28 (before ADRs 4107 and 4211 cut the read): dhl 53.07,
imm1344e 31.31, bug1716047 2.23 ms. **Read with the load**: the merge column moves by more than any cut
here, and dhl's median ran 46 to 146 ms across the two sittings.

**What the layout and conversion columns are.** Every sampled form's root subform flows (page 279), so
today's layout declines the root and places only the page area's background; the glyphs are the page
backgrounds' `draw`s. These are floors that the flowed slices will raise. The conversion's price per glyph
is the one to carry forward: 0.008 ms for 71 glyphs and 0.012 for 103, about 0.12 µs a glyph warm, so all
27 593 characters of dhl's `draw`s would convert in about 3.3 ms — page one holds a fraction of them. The
layout's *first* is the faces' loading: on `xfa_bug1716047` one embedded 980 KB TrueType inflated and its
character map built, 11.5 to 43.7 ms across the two sittings, the same load a page drawn in that face
pays when it is interpreted.

**Against `doc/checks/launch-path.toml`.** The one `/NeedsRendering` launch row is `xfa_filled_imm1344e`:
its `first_page_ms` band on this machine is 68.2 .. 102.6 ms and its `peak_anon_mib` 1.5 .. 3.0 MiB. The
layout and conversion add 3.5 ms at their first, inside the time band. The read and merge are what does
not fit, as ADR 4099 named: its memory with the read is 6.5 .. 12.0 MiB against 1.5 .. 3.0, and on dhl
the read ends after the device in about half the cold children. Not measured here: the layout's and the
conversion's own memory, which the round that wires the switch measures in the gate's own units.
