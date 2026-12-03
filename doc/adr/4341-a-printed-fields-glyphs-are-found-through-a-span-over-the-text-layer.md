# 4341 — A printed field's glyphs are found through a span over the text layer, not a field on every mark

Session 2506. Status: **accepted**, built. Context: ADR 4340 (check 1 needs, from the print display
list, which annotation a mark came from and the Unicode of a glyph); RFC 0017 §6 ("Measure whether
the list carries annotation provenance and glyph Unicode. Build what is missing as a field on the
existing list item, not a second list").

## What was measured

- `pdf_render::Command`, the display list's item, carries neither. A glyph is a `Fill` of a shared
  outline; nothing in it names a character or an annotation, and 320 sites in the workspace build
  one. `pdf-render` is the layer that knows paths and paints and nothing of PDF's objects or text.
- The interpretation that builds the print list already carries glyph Unicode beside it:
  `Interpretation::text_layer`, one `Placed` per shown code with its readback range and its quad in
  the list's own space. It is what selection reads, and it holds codes in rendering modes 3 and 7.
- Provenance was carried only for a tagged document's annotations that a structure element claims
  (`Interpretation::objects`), so an untagged form had none.

## Decision

1. **Provenance is one span per drawn annotation**, `Interpretation::annotations: Vec<AnnotationMarks>`:
   the annotation's object, the range of the text layer its appearance placed, the entries of that
   range that painted nothing, and its §8.10.2 clip as a rectangle in the list's space. It is the
   shape the interpretation already uses for marked content, artifacts and object items: a span over
   the existing list, not a second list of marks.
2. **Not a field on each `Command` or each `Placed`.** A field on `Command` would grow every mark of
   every page, screen pages included, for a question only a print job asks, and would put PDF's
   objects into the rasteriser's layer. A field on `Placed` would grow every glyph of every page by an
   object number to say something only the glyphs of annotations need. A span costs one entry per
   drawn annotation and nothing on a page without annotations, and the display list is unchanged.
3. **"Painted" is recorded where the code knows it.** A code in §9.3.6's modes 3 or 7, of size zero,
   or with no outline in its font is placed for selection and leaves no ink, so it is listed in
   `AnnotationMarks::unpainted` while an annotation is being drawn, and only then. A reversed string's
   codes (§14.8.2.5.3) enter the layer after the loop and are not listed: the record says so.
4. **Check 1 is `pdf_model::printed::check`**, over the interpretation the print list came from,
   and `viewer_core`'s `Query::PrintPage` runs it on every page it answers, so every route a print
   takes passes through it before anything is spooled. Its result is `PrintPage::fields`, and each
   field that did not print its value is a sentence among `PrintPage::reports`.
5. **Free on a page that is not printed.** The launch gate's regate measured a form's first frame
   (`opt_demo.pdf`, nine widgets) at 3305.1 thousand instructions against a band topping at 3183.0.
   A callgrind count of `callgrind_interpret` on that page found the cost: `appearance::repairs`
   ran a whole `Field::read` per widget and so parsed parent fields the first frame never otherwise
   reads. So the spans are recorded under `Purpose::Print` alone, and a code that painted nothing
   is noted in branches the painting path never takes (§9.3.6's modes 3 and 7, size zero, no
   outline), behind the flag a print sets while an appearance runs. ADR 4342 orders the repair's
   questions for the same reason.

## Consequences

- The check reads glyphs inside the clip's bounding rectangle. A `/Matrix` with a shear makes that
  rectangle larger than the clip, so the check can then accept a glyph the clip cuts; it never rejects
  a glyph that prints. An inner clip, white text and a glyph drawn under another mark are not seen.
- A confined viewer's `Reply::PrintPage` carries the sentences and not `fields`; a host behind the
  confinement reads the losses from the reports.
