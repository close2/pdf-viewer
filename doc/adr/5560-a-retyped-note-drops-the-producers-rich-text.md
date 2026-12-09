# 5560 — A retyped note drops the producer's rich text

Session 2669. Status: **accepted** and **built**. Context: ISO 32000-2 Table 172 (`/RC`), Table 177
(`/RC`, `/DS`), §12.5.6.2 NOTE 1, §7.5.6; review 2379 finding N01; ADRs 1635, 1721. Code:
`crates/pdf-model/src/view/writing.rs` (`write_retypings`), `crates/pdf-model/src/view/markup.rs`
(`ViewState::set_free_text`, the added-annotation branch). Test: `pdf-model` `forms_suite`
`variable_text::a_retyped_note_leaves_no_rich_text_saying_the_old_words`.

## Context

A retyping — a free text annotation edited in place, a text note edited in its popup, a script's
`Annotation.contents` — wrote Table 166's `/Contents` and left the producer's `/RC` as it was. This
program shows the new text because `rich_text::for_free_text` and the popup let `/Contents` win
where the two disagree (ADR 1635). A reader that follows the tables does not: Table 172's `/RC` is
what "shall be displayed in the popup window when the annotation is opened", and Table 177's is
what "shall be used to generate the appearance of the annotation". So the colleague whose note was
corrected saw the old words, and the saved file stated two texts for one annotation, which
§12.5.6.2's NOTE 1 expects never to happen. Commenting tools write `/RC` on nearly every note.

## Decision

1. **A retyping removes `/RC`** from the dictionary it writes: a file's own annotation in
   `write_retypings`, and an added one (an import's carried `/RC`) in `set_free_text`. The rich text
   held the producer's words and their formatting, and the person's typing replaced the words; a
   rich body rebuilt around the plain text would claim a formatting nobody chose. With no `/RC`,
   `/Contents` is the annotation's one text, for every reader.
2. **`/DS` stays.** Table 177's default style is what this program drew the retyped plain text in
   (`for_free_text` with a retyping), and with no `/RC` beside it a reader that regenerates the
   appearance from `/Contents` in that style draws what was drawn. Review 2379 suggested removing
   it as styling `/RC` only; it also styles the plain text, so it is kept.

## Consequences

- A corrected note reads the same in every reader that follows Tables 172 and 177.
- The producer's formatting of a retyped note is gone; what remains is its default style.
