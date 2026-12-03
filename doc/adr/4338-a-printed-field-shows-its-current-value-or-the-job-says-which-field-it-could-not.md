# 4338 — A printed field shows its current value, or the job says which field it could not

Session 2504. Status: **accepted**, built in part: points 1, 2 and 4 are today's `pdf-model`
(`appearance::regenerates`, `variable_text`, `rich_text`); points 3, 5 and 6 are owed, by RFC 0017's
first phase. Context: ADR 4337 (the losses and the four levels); `doc/questions/A1607` (XFA's layout);
RFC 0011; the owner's words of 2026-12-03, quoted in RFC 0017 §0.

## Context

The defect the owner named is a field whose value is on the screen and not on the paper. Three ways
to produce it exist in other implementations (ADR 4337): the widget left out of the printed page, a
value with no appearance stream that the print path does not construct, and a choice field whose
selection is drawn on the screen by the window's control and not by the page. This tree avoids the
first by having one interpretation. This ADR is about the other two, and about the files that make
them likely.

## Decision

1. **The value printed is the current one**: the view state's `FieldValue`, which is the value the
   person typed and has not saved, an imported or reset value, or a calculated one, exactly as the
   screen draws it. A print never reads `/V` past the view state.
2. **When an appearance is constructed** follows §12.7.4.3: "the PDF processor shall construct an
   appearance stream dynamically at rendering time" for variable text, and for a field with the
   RichText flag "the entire annotation appearance shall be regenerated each time the value is
   changed". So a widget is constructed when it has no `/AP`, when Table 224's `NeedAppearances` is
   true, and whenever the view state's value is not the stored one.
3. **A stored value whose appearance shows no text is repaired, and the repair is named.** Table
   225 says: "A PDF writer shall include this key, with a value of true , if it has not provided
   appearance streams for all visible widget annotations present in the document." A file whose
   `/V` is non-empty, whose `NeedAppearances` is absent or false, and whose widget's normal
   appearance shows no text at all (no text-showing operator, or an empty `/Tx` marked-content
   sequence) is a writer that broke that sentence. It is treated as if the key were true for that
   widget: the appearance is constructed from `/V`, and the job reports "field *name* (object *n*,
   page *p*): its appearance showed none of its value; constructed from /V". This is a repair of a
   malformed file under `CLAUDE.md`'s robustness question, and it is reported. It is never silent.
4. **Comb (Table 231 bit 25), multiline (bit 13), password (bit 14) and rich text** are
   constructed as the screen constructs them. A construction that loses characters is a **loss**
   under ADR 4337 point 5. That covers `variable_text::Owed::NoFont`, `FontNotInResources`,
   `FontUnusable`, `CharactersNotInFont`, `FormsNotInFont`, `ListBoxSelection`,
   `RichTextUnapplied`, and a choice field whose selection cannot be drawn. A substituted font that
   draws every character (`FontSubstituted`) is reported and is not a loss. `Truncated`, a value
   longer than a field that does not scroll, prints as the field's rectangle clips it. That is the
   producer's field, and the job says so at `warn`.
5. **An appearance that shows text other than the value** is drawn as the file states it. §12.5.5
   makes the appearance stream what is rendered, and a different rendering would be this program
   deciding which of the file's two statements is true. The job names the field, the text shown and
   the value. `doc/questions/Q1762` question 5 asks whether the owner wants the value instead.
6. **XFA.** A static or hybrid form prints its AcroForm widgets, because the AcroForm of a hybrid
   file is the form (`CLAUDE.md`). A form whose Table 29 `/NeedsRendering` is true prints its
   pages only once RFC 0011's layout generates them (A1607). Until then, printing the page the file
   holds for processors that decline would print a notice in place of the form. So it is a loss
   that names the document. The default refuses it; at `off` it prints that page and says what it
   is.

## Consequences

- Points 3 and 5 need a reading of the stored normal appearance's text. It is the content-stream
  text extraction `pdf-model` already runs for selection, and it is run only for widgets whose
  field has a stored value, only on the print path.
- No field is ever printed blank in silence. A field is printed with its value, printed with a
  named repair, or the job is refused or warned about by name. ADR 4340 checks the first two
  against the value.
