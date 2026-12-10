# 6093 — A person's text whose `/DA` names no face is set in Helvetica

Session 2736. Status: **accepted**.
Context: ISO 32000-2 §12.5.2, §12.7.4.3, §9.6.2.2, Table 177, Table 228; ADR 0304 (a retyped note
written without `/AP`), ADR 2548 section 2 (the construction owed), ADR 6069 (§12.5.2 re-read: the
`/DA` fallback is the cheaper half); ADR 0112 (a stood-in `/DA` font).
Code: `crates/pdf-model/src/variable_text.rs` (`Request::persons`, `FALLBACK_FONT`,
`set_in_fallback`, `Owed::SetInFallback`, `Owed::has_no_face`), `crates/pdf-model/src/appearance.rs`
(`field_text`, `free_text_layout`, `accepted_prefix`, `regenerate`).
Test: `crates/pdf-model/tests/default_appearance_fallback.rs`.

## Context

§12.5.2: "A PDF writer shall include an appearance dictionary when writing or updating the PDF file
except for the two cases listed below". §12.7.4.3 builds a field's appearance from its `/DA` and its
value, and its `/DA` "shall include a Tf (text font) operator along with its two operands". Three
refusals in `variable_text::lay_out` left a value with no face at all: a `/DA` with no `Tf`
(`Owed::NoFont`), a font that will not load even as a substitute or cannot be addressed by character
(`FontUnusable`), and §9.7.5.1's writing mode 1 (`VerticalWritingMode`). For the file's own value
the refusal is right: the producer's stream stands. For a value a person typed it was wrong twice.
A filled field kept the producer's stream, which draws the value the field no longer holds, under
`/NeedAppearances`; a retyped note was written with no `/AP` (ADR 0304), the departure on §12.5.2.

## Decision

**A person's text whose `/DA` names no face is set in §9.6.2.2's Helvetica** (`FALLBACK_FONT`), out
of this binary. The construction is §12.7.4.3's own. Every operator the `/DA` states is replayed:
the colour, `Tc`, `Tw`, `Tz` and `TL`, and its `Tm` frames the lines. The size is the stated one, or the clause's auto-size
where no `Tf` states one. The marks are the field's value or the note's text and nothing else, so
this is the variable-text line of the authoring fence, not new content. The face is a choice,
because the standard names none. It is the one the editor's own notes use (`view::markup`'s
`/Helv`), so the value draws the same on every machine. A value it cannot encode is asked of the
machine as any stood-in face's is (ADR 1414). Where that falls short too, the original refusal
returns, because the fallback's resource name is ours and a report naming it would be false.

**"A person's" is `Request::persons`**: `FieldValue::Edited` in `field_text`, a retyped note in
`free_text_layout`, and `accepted_prefix`, which measures what a person types as it will be drawn.
The screen and the file take the same route (ADR 2548's one chooser). The file's own value, a reset's
`/DV`, an import and a rich text route keep the refusal.

**The name is one the stream's resources do not hold**: `/Helv`, or `/Helv0`, `/Helv1`, … where
`/DR` defines it. The font goes into the appearance's `/Resources` beside the form's, and §7.3.7 lets
a dictionary hold one value under each key.

**Reported, not silent**: `Owed::SetInFallback` carries the refusal it replaced. A field's report
puts it on `Written::unconstructed` and sets Table 224's flag. That says two true things: here is the
value, and here is why the face is not the one the `/DA` asked for.

**`regenerate` now writes the stand-in font into the spliced stream's `/Resources`.** A font the
layout invented (ADR 0112's stand-in, or this fallback) was laid out and named by the spliced `Tf`,
but it was left out of the resources a save wrote. Another reader then met a `Tf` naming nothing.
A constructed stream already wrote it (`with_stand_in_font`).

## Consequences

- §12.5.2 stays `departed`, now on one case only: text that no compiled-in face, and no face this
  program may write, covers, whether retyped or added. Meeting that needs a face covering
  everything a person can type, which is a stack decision (ADR 6069). ADR 2548 section 2's owed
  construction is built.
- No fixture reaches writing mode 1 with a loadable vertical font, since it would need an embedded
  program. The no-`Tf`, no-`/DA` and unusable-font routes are tested. The vertical route goes
  through the same `has_no_face` arm.
- Cost: a person's value in such a field is drawn in a face the producer did not name. The
  alternative was a stale value or no appearance, so the cost is said by the report.
