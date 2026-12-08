# 5133 — A Type 1 program's encoding assignments are read by PostScript tokens

Status: **accepted and built** (`pdf_font::type1::assigned_codes`, `PostScriptTokens`). ISO 32000-2
§9.6.5.2, §9.9.1 (NOTE 2), §7.2.3 Table 2; ADR 2956.

## Context

Round 2616 surveyed `batch4` (`LIBRE_OFFICE`, `OOO`, `pdf.js`; 9499 documents). The head of the
font refusals, 16 documents in the first two trackers and 2 in the third, was `font /F… could not be
parsed: no character code maps to a glyph`. Every one embeds a whole Type 1 program with no
`/Encoding` in its font dictionary, so §9.6.5.2's built-in encoding decides every code, and every
one writes that encoding as

```text
dup 32/space put
```

with no white space between the code and the name: the FontForge output LibreOffice embeds whole
(Culmus Hebrew faces, Latin Modern, Helvetica Neue). `assigned_codes`, which says which codes the
cleartext `/Encoding` array assigns (ADR 2956), split each line on white space, so `32/space` was
one field, no assignment matched the `dup <code> /<name> put` shape, every code was read as
left to the `.notdef` fill, and the font was refused. `pdftoppm` draws the text.

## Decision

The cleartext portion is "written using PostScript syntax" (§9.9.1's NOTE 2), where `/` is a
delimiter: §7.2.3 states the same rule for PDF in the same characters, "[a]ny of these delimiters
terminates the entity preceding it and is not included in the entity". So the scan now reads
tokens — white space separates them, a name keeps its leading `/`, every other delimiter is a token
of one byte — and an assignment is the four tokens `dup`, an integer, a name and `put` in a row.
`dup 32/space put` and `dup 32 /space put` are the same four tokens; `putinterval` is not `put`.
Nothing is repaired: the program is conforming and was misread, so no repair class is logged.

## Consequences

- `LIBRE_OFFICE-50642-2.pdf`'s Hebrew text draws as `pdftoppm` draws it; the round's record has
  the survey's counts before and after.
- `issue845r.pdf` in the tracked corpus writes its array the same way, with CR line ends; its
  font dictionary states `/WinAnsiEncoding`, so the built-in array decides none of its codes, and
  its golden page is not expected to move.
- The scan is still not a PostScript interpreter: a program that builds its array by another
  construction is read as assigning nothing, as before.

## What would change this

A program whose array a PostScript interpreter reads differently from these four tokens — an
assignment split by a comment, say — would be read against the Type 1 format's own grammar.
