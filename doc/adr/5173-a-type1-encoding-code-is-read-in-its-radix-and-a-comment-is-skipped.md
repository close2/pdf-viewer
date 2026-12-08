# 5173 — A Type 1 encoding code is read in its radix, and a comment is skipped

Status: **accepted and built** (`pdf_font::type1::postscript_integer`, `PostScriptTokens`). ISO
32000-2 §9.6.5.2, §9.9.1 (NOTE 2); the PostScript Language Reference, third edition, section 3.2.2;
ADRs 2956, 5133.

## Context

Round 2621 surveyed the issue-tracker trackers no round had walked (`batch1`, `batch2`, `batch3`,
`batch6`). Among the font refusals was `no character code maps to a glyph` on Adobe programs of
1988 — `Universal-NewswithCommPi`, `Universal-GreekwithMathPi`, `Carta` — embedded whole with no
`/Encoding` in the font dictionary, so §9.6.5.2's built-in encoding decides every code. Each writes
its array in octal, one assignment to a line, a comment after it, carriage returns between lines:

```text
dup 8#40   /space   put %032 space
```

`assigned_codes` (ADR 2956) read a code only as a decimal integer, so it found no assignment, every
code was read as left to the `.notdef` fill, and the font was refused. `read-fonts` resolves the
same array by the radix rule, and `pdftoppm` draws the glyphs.

## Decision

The cleartext is "written using PostScript syntax" (§9.9.1's NOTE 2), and the PostScript Language
Reference's section 3.2.2 admits a radix number, `base#number`, the base a decimal integer from 2
to 36 and the digits that base's, letters above 9 in either case. `postscript_integer` reads both
forms; a base out of range, a digit the base lacks or a sign after `#` is no number, and the
assignment is passed over as any `dup` that is not one. The same section makes everything from `%`
to the end of its line a comment, so the tokenizer now skips a comment whole — an assignment
written inside one is text — with the line ending at a line feed or a carriage return.

Nothing is repaired: these programs conform and were misread, so no repair class is logged.

## Consequences

- In `batch1/PDFBOX` it reaches 7 of the 9 documents refused this way: `PDFBOX-1084-0`, `-2127-0`,
  `-2348-0`, `-2403-10`, `-4152-0`, `-4152-1`, `-4569-0`; the Carta symbols of `PDFBOX-2348-0`'s
  first page match `pdftoppm`'s beside it.
- A census of the tracked `pdf.js` corpus for an assignment with a radix code finds no document
  (calibrated on `PDFBOX-2127-0.pdf`), so no golden page is expected to move.
- The scan is still not a PostScript interpreter; a program that builds its array another way is
  read as assigning nothing, as before.

## What would change this

A program whose array a PostScript interpreter reads differently from these tokens — a string
holding `%`, say, or an assignment built by a procedure — would be read against section 3's grammar.
