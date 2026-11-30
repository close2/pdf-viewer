# 4046 — The Qt page answers the primary button, and its toolbar has names

Session 2401. Status: **accepted**. Context: review 2392 findings Q05 and Q11; ADR 0526 (three
windows answer one input alike).

**Q05.** `PageArea::mousePressEvent` and `mouseReleaseEvent` reported any button as
`PointerAction` 1 and 3. A right or middle click selected text, followed a §12.5.6.5 link, and
pushed a §12.6.3 button and ran its `/D` and `/U`. The control path in the same file, and
`viewer-gtk`'s page, answer only the primary button. **Decision**: the page ignores a press or a
release of any button but `Qt::LeftButton`, so a drag begins only with the primary button too.

**Q11.** The navigation toolbar's five actions showed only the glyphs `‹ › − +` and `Fit`, and
AT-SPI took each glyph as the button's name. **Decision**: each action keeps its glyph, carries its
words as a tooltip (through `plainTip`, ADR 4044), and its button carries the same words as its
accessible name: "Previous page", "Next page", "Zoom out", "Zoom in", "Fit the page".
`viewer-gtk`'s buttons have the same gap (review 2392 names `host/window.rs` 663 to 683). That is
another crate's round.

**Evidence.** `window_checks` sends right and middle press and release events to the page and
counts the press and release actions that reach the host: 4 before, 0 after. It reads each toolbar
button's `QAccessible` name and its tooltip as shown: the glyphs before, the words after.
