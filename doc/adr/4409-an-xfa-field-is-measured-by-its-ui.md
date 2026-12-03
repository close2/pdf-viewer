# 4409 — An XFA field is measured by its ui, and displayed through its picture

Session 2517. Status: **accepted**, built. Context: review 2489-Z02; XFA 3.3 Appendix B pages
1512–1517, page 164 (Rule 3), page 758 (`items`), page 650 (`checkButton`); ADR 4278.

## Context

The layout set every field's raw bound value as text whatever its `ui`: a check box bound to `1`
was one character wide, an image field's base64 became a run as wide as the data, and a date
field showed its canonical value instead of its output picture's.

## Decision

1. A field's content follows Appendix B: a `checkButton` is its `size` (10pt where absent) and
   margins, with no text; a `button` has none (its caption sizes it); `textEdit`, `numericEdit`,
   `dateTimeEdit`, `choiceList` and an absent `ui` show the value as text.
2. The text shown is the choice list's display item for the saved value (page 758), then the
   `format` picture's output (page 164, Rule 3) in the prevailing locale. A value the picture
   cannot write is shown as it is (page 527); a picture this reader does not read is declined.
   `lay_out` takes the `LocaleSet` for this.
3. Declined by name, no text set: `imageEdit` (the image's size is unread), `barcode`
   (symbology), `signature` and `passwordEdit` (implementation-defined; a password is never shown),
   rich text, and any other `ui` element.

## Consequences

`lay_out`'s signature gained a `&LocaleSet`; its callers are the tests and the `xfa_layout` fuzz
target. Appendix B's "growable? No" for text, numeric and image fields is not applied here: pages
275–277 make a field without `w` or `h` growable, and reconciling the two is left as it was.
