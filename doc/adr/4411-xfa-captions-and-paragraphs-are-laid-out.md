# 4411 — XFA captions and paragraphs are laid out

Session 2517. Status: **accepted**, built. Context: review 2489-Z04; XFA 3.3 pages 278–279
(Example 8.6), 643–645 (`caption`), 800 (`para`), Appendix B.

## Context

A stated `caption` or `para` was laid out as if absent: a captioned growable field was sized to
its value alone and its text placed at the top left, contrary to Example 8.6.

## Decision

1. A caption (field, draw, exclusion group) takes a region left, right, above or below the content
   (page 643; `left` the default), as wide or tall as its `reserve`, or else as its own text and
   margins (page 644). The natural size is content plus caption plus margins; the usable region is
   the content region less the caption's. Its text is set in its region, in its font and `para`,
   before the content's runs. `hidden` and `inactive` captions take no region, `invisible` ones
   take it and set no text.
2. `para` sets `hAlign` left, center and right, `vAlign` top, middle and bottom, `marginLeft`,
   `marginRight`, and `spaceAbove` and `spaceBelow` around each paragraph (U+2029 ends one).
3. Declined by name: an `inline` caption, a caption whose content is not text, and `lineHeight`,
   `textIndent`, `justify`, `justifyAll` and `radix`.
