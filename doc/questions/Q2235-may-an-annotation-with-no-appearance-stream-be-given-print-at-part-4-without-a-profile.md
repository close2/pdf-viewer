# Q2235 — May an annotation with no appearance stream be given Print at part 4 without a profile?

Source: round 2734 (ADR 6078); `doc/questions/A448`, `doc/questions/A2079`.
Status: **open** — answered when `A2235-may-an-annotation-with-no-appearance-stream-be-given-print-at-part-4-without-a-profile.md` exists beside this file.

## What was found

`annotations/flags-entry-present` (ISO 19005-2 and ISO 19005-4 section 6.3.2: every annotation
but a `Popup` states `/F` with Print set) is the converter's second authorise-only class: 56
sources stopped by it alone. 47 are veraPDF fixtures whose annotations carry an appearance. The
real files are six `Link` sets with no appearance dictionary and a visible border (width 1, a
colour of three components). A448 keeps writing `/F 4` a loss to authorise, because ISO 32000-2
Table 167 reads a clear Print bit as "never print"; A2079 lets it decide itself where nothing the
rewrite reaches marks anything.

## Why it needs the owner

Table 167's Print entry in ISO 32000-2 ends: "If the annotation does not contain any appearance
streams this flag shall be ignored." So for an annotation with no appearance stream the bit
states nothing at all, clear or set, and writing it changes nothing the base standard says about
the printed page. That holds where the base standard is ISO 32000-2, which is PDF/A-4's. ISO
32000-1's table (Table 165), PDF/A-2's base, has no such sentence: there a clear bit means never
print, with or without an appearance. A448 was given on the "never print" reading without this
sentence beside it, and a round does not narrow an owner's answer by reading it (ADR 4853).

Five sources would convert unauthorised at a part 4 target: three JHOVE files (`UMTRI-2000-15`,
`wp375`, `wp376`) at 4 and 4e, PDFBox's `attachment.pdf` at 4e and 4f, and one veraPDF fixture.

## Options

1. **Decide itself at part 4 where no annotation the rewrite reaches has an appearance stream**
   (recommended). The build is one more condition beside A2079's in `answer_of`; part 2 keeps
   A448's ask.
2. Decide itself at both parts. Not recommended: at part 2 the base standard's reading is "never
   print", and the output would print a border the source did not.
3. Keep A448 as it is everywhere; the report goes on naming the cost.

## What the tree does meanwhile

Asks for `--authorise annotation-printing`, as A448 says; profiles answer with `preserve`.
