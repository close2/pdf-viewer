# 2367 — Synthesised annotation appearances, audited per subtype

A read-only round over main at `1770b6cff`, worked in the worktree `pdf-viewer-audit3`. It read the
appearances `pdf-model` builds when an annotation has no `/AP`. Each was read against ISO 32000-2
§12.5.2 (Table 166), §12.5.4, §12.5.5 and §12.5.6's per-subtype tables (175 to 195), and against
the documented choices: ADR 2818, ADR 0906, ADR 3581, `cloud.rs` and `icon.rs`'s module comments.
The findings are in
[`2367-annotation-appearances-audit/findings.json`](2367-annotation-appearances-audit/findings.json),
in review 2038's schema: **8 findings, 2 medium and 6 low**. Nothing was built and nothing was fixed.

Review 2332's M01 to M06 are not filed again. M04, FreeText reading the form's `/Q`, now reads
Table 177's own default (`free_text_layout`), and that was checked. Reviews 2175, 2194, 2038 and
2307 to 2366 were searched for overlap. 2194's M154 and M167 are the sibling sites of E06, and
E06 is the appearance module's own instance, which that inventory does not list.

## Method

The clauses were read in `doc/md/`: Table 166's `/C`, `/Border`, `/CA`, `/ca` and `/BM` rows,
§12.5.5's composition sentence, and Tables 177 to 185. The code was read by range in
`appearance.rs`:

- `for_annotation_in` and `construct`'s arms;
- `link`;
- `square_or_circle`, `polygon`, `ink` and `line`, with `caption`, `draw_endings` and `draw_ending`;
- `text_markup`, with `Quad` (`read`, `bar`, `squiggle`);
- `free_text`, `callout`, `free_text_border` and `free_text_layout`;
- `text_icon`, `symbol_icon` and `draw_icon`;
- `Border` (`geometry`, `from_style_dictionary`, `draw`, `relief`, `apply`);
- `Stream`'s operators;
- `differences`, `cloudy`, `line_endings`, `points` and `pairs`.

Outside `appearance.rs`, the round read `cloud.rs`'s `radius` and `cloud`, and `annotation.rs`'s
`construct`, opacity, blend mode, `pressed_mark` and `anchored_icon`. It also read the archive
conversion's two calls of `for_annotation_in` and `view/writing.rs`'s `write_added_appearance`.

A Sonnet subagent made a census of the 18 appearance test files: which subtype, entry and route
each covers, and where each test's expected values come from. Its answers were spot-checked by grep.

## What holds

- **Each subtype that is refused is refused on a stated reading.** Stamp, Caret, Redact,
  PrinterMark, TrapNet, Watermark, 3D and RichMedia are refused with a sentence naming the clause.
  A Movie poster and a RichMedia snapshot are placed by a choice reported out loud.
- **The geometry follows the tables.** `/RD` is read in left, top, right, bottom order, and an
  inverting `/RD` is ignored and logged. `/LL`, `/LLE` and `/LLO` take ADR 2818's directions.
  Every Table 179 ending is drawn, including the 30-degree Slash and the reversed arrows. A
  polyline's `/LE` sits on its first and last vertex and follows the leg it ends. A polygon's
  `/Path` outranks `/Vertices`, and an Ink's `/Path` outranks `/InkList` (EC3 #444). `/CO` and `/CP`
  place the caption, and an inline caption breaks the line.
- **Text markup accepts either vertex order.** Strike-out sits at mid-height, and the underline's
  position is ADR 2818 §4's stated choice. Highlight multiplies.
- **Borders follow Table 166's NOTE and Table 168.** `/BS` outranks `/Border` whole, corner radii
  included. `/D` defaults to `[3]`. The phase is 0. `U` is raised by half its width so that it
  stays inside `/Rect`. `B` and `I` draw the relief.
- **Cloudy borders honour the border's width and dash.** `/I` is clamped to 0 to 2 and logged,
  and the scallops bulge to the outside of either winding.
- **`/BM` applies on both paths, and `/CA` and `/ca` on the constructed path only.** This is
  Table 166 as EC3 and pdf-issues #850 leave it.
- **The choices are recorded as choices**: a link with no `/C`, black for a FreeText border and
  callout, the icons' artwork, the ending size, and the caption's face and size.
- **No test's expected value is attributed to another renderer** (census Q6).

## Findings, by fix group

**G1. Written appearances should match the drawn ones (E01, E02, and E08's second part).** These
are the most serious. The viewer draws a construction under the annotation's `/CA` and `/ca`, but
the stream `for_annotation_in` writes carries no opacity. Table 166 then forbids every reader to
use `/CA`, so a converted file shows a translucent markup as opaque (E01). The viewer draws a Text
icon in the 20-unit square `anchored_icon` hangs from `/Rect`'s corner, but the written stream
fills the largest square in `/Rect` (E02). Both errors appear only in a file this program writes,
and no test reads that stream for a markup subtype.

**G2. Line geometry choices (E04).** Endings are stroked with the line's dash pattern, and the
choice is not documented.

**G3. Icons (E03, E07).** FileAttachment and Sound ignore `/C`, on an argument that reads Table
166's common row as Text's own. `text_icon`'s comment still calls those subtypes refused.

**G4. Free text (E05).** The text is laid out over its own border, though the widget path insets
its text.

**G5. Point arrays (E06).** These are truncated silently at the first bad number.

**G6. Test evidence (E08).** No test covers a rotated quad, and the FileAttachment tests cite no
clause.

## Suggested order

G1, then G4, G2, G3, G5, G6. G1 writes wrong marks into files that other readers display. G4 is
wrong pixels on the most common synthesised markup with text. The others are narrow choices or
reporting gaps.

## Not read

- The `widget` path: 2332's area, and `push_button_icon` beyond its call.
- `icon.rs`'s figures, beyond their stated status as invention.
- `rich_text` layout and `variable_text`'s font resolution.
- `popup.rs`'s window drawing, beyond its `/C` reader.
- `movie_poster`'s and `fitted_image`'s arithmetic.
- §12.5.6.24's Projection, beyond the arm that draws nothing.
- The GPU backend's treatment of the constructed opacity.

No page was rendered and no test was run.
