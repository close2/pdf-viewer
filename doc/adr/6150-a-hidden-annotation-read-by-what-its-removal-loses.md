# 6150 — A hidden annotation, read by what its removal loses

Session 2743. Status: **accepted**, read, not built. Context: ISO 19005-2 section 6.3.2, ISO 19005-4
section 6.3.2; ISO 32000-2 §12.5.3 (Table 167), §12.6.4.11; ADRs 1234, 6149; round record 2743.

## Context

After ADR 6149, the next class in round 2728's authorise-only ranking that the same question
reaches — *does the removal take anything a reader is given?* — is
`annotations/printable-and-visible`, which stops 13 sources alone (`hidden-annotation`). ADR 1234
made removal its default answer, because showing an annotation somebody hid puts a mark on a page
its producer kept off. The census is round 2721's conversion stage; each source was re-read with
`qpdf`.

## The sources

| what the annotation is | sources | what removal loses |
|---|---|---|
| no Print flag (`/F 0`, `/F 5`, `/F 8`, `/F 36`): a mark on screen | 6 | that mark, and for the Isartor Circles their popup text |
| Print with NoZoom and ToggleNoView (`/F 268`, veraPDF part 4 `6-3-2-t02-fail-e`) | 1 | a mark shown on screen and on paper |
| a link with no Print flag (PDFBox `5811-362972`) | 1 | the mark and its destination |
| Hidden, in a tagged document, with markup text or a field (PDF/UA fixtures) | 3 | the text, the field's widget, the structure it is described by |
| Hidden, a Circle with `/Popup`, `/T`, `/Subj` (Isartor `6-5-3-t02-fail-c`) | 1 | its popup's text |
| Hidden, a Line with nothing but its appearance (veraPDF part 4 `6-3-2-t02-fail-b`) | 1 | nothing a reader is shown |

Table 167's Hidden flag reads "do not render the annotation or allow it to interact with the user,
regardless of its annotation type or whether an annotation handler is available". So for the last
row the annotation gives a reader nothing at all, and its removal would cost nothing — **while
the flag stays set**. Its own NOTE 1 names the "ability to hide and show annotations selectively",
and §12.6.4.11's hide action clears it. ISO 19005-2 section 6.5.1 forbids that action, but ISO
19005-4 section 6.6.2 admits JavaScript, which can do the same.

## Decision

The loss stands for twelve sources: each loses a mark, text or a field. The one candidate is left
for a construction of its own, not built here. Its predicate is ADR 6149's tests 2 and 3 with the
Hidden flag set, together with a document-wide reading: no action and no script left in the output
can clear the flag. That reading is the converter's action walk (`actions.rs`), not the annotation's
dictionary, and it is the next round's to build.
