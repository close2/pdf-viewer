# 4448 — Check 3's read-back is held to one level a channel, and its check 1 is the oracle's ink kept

Session 2523. Status: **accepted**. ADR 4428 point 1; ADR 4340 checks 1 and 3; ADR 4426 point 1.

## Context

ADR 4428 point 1 asks every exact row of the read-back to be byte-equal with the oracle and check 1
to run on the read-back list. Two facts of the first round stand in the way of both as written:
colours leave as ECMA-388 section 15.2's eight-bit sRGB (ADR 4426 point 1, the owner's `Q1835` still
open), and glyphs leave as shared path geometry with no text (ADR 4422 point 4).

## Decision

1. **The bound is one level a channel, derived.** A channel quantised to the nearest of 256 levels
   is off by at most half a level, and a coverage and an alpha of at most one multiply it before the
   raster rounds — so at most one level. Every other number crosses bit for bit, images are lossless
   and a fallback is the oracle's pixels, so a pixel two levels off is a defect, and
   `print_job::check::LEVEL_BOUND` is the constant every test asserts.
2. **Check 1 on the read-back is: every pixel the oracle inked is within the bound in the
   read-back.** A field value the writer lost is ink the oracle drew and the read-back did not, so the
   property catches that loss wherever it stands, and it needs no text. ADR 4340's fixtures assert it
   on every printed page, beside check 1 itself on the oracle's list.
3. **Reading the Unicode of the read-back is owed** to ADR 4422's rebuilt fonts (`UnicodeString`) or
   its point 2 provenance table, and is the Windows half's need before it is this half's.

## Consequences

A writer that changes a colour by two levels, moves a glyph, drops a mark or mis-orders a clip fails
on Linux in every round that touches it. A writer that changed only text would not fail here, and
nothing writes text yet.
