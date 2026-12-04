# 4481 — Check 1 on the read-back reads the glyph runs' text

Session 2527. Status: **accepted**. Supersedes ADR 4448's stand-in for check 1, and keeps its bound;
ADRs 4340, 4428 point 1.

## Context

ADR 4428 point 1 asks that check 1 run on the read-back as well. While the package held glyphs as
paths, ADR 4448 put "every inked pixel kept" in its place. Now the package carries text (ADRs 4477
to 4479).

## Decision

1. `xps::read_pages` returns each page's glyphs beside its list. A glyph carries the text its
   cluster maps to it, and the centre of its outline's box in the list's space.
2. `check::text_kept` takes each field `pdf_model::printed` read as text (`FieldOnPaper::is_text`).
   It reads the package's glyphs whose centres stand inside the widget's box (`FieldOnPaper::area`),
   in drawing order, with the same hundredth of a unit of slack. It compares them with what the list
   held there, whitespace aside. A field whose text differs is a `TextLost`. A check box or radio
   button prints a state and no text, and stays with the ink check.
3. The ink check stays beside it: a field's text may be in the package and still be drawn wrong.

## Consequences

All 19 of ADR 4340's fixtures pass both checks. A plant that drops `UnicodeString` fails check 1 on
every text fixture. A plant that unflips the read-back's y axis fails the bound by 229 levels.
`FieldOnPaper` gains two fields, which the confined protocol carries, and loses `Eq`, since its
area is in `f32`.
