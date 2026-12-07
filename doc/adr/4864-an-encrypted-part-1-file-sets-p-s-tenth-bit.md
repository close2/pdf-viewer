# 4864 — An encrypted part 1 file sets `/P`'s tenth bit

Session 2582. Status: **accepted**. ISO 14289-1 section 7.16; ISO 32000-1:2008 7.6.3.2, Tables 21
and 22.

## Context

Section 7.16: "An encrypted conforming file shall contain a P key in its encryption dictionary (ISO
32000-1:2008, 7.6.3.2, Table 21). The 10th bit position of the P key shall be true." The check did
not read it; veraPDF fails 7.16-t01-fail-a, whose `/P` is -3904.

## Decision

`pdfua::security`, part 1 only: where the trailer states `/Encrypt`, a `/P` that is absent or whose
tenth bit (Table 22 numbers from 1 at the low-order bit: the value 512) is clear is
`Unmet::AccessibilityPermission`. Part 2 states no such sentence, and ISO 32000-2's Table 22 makes
the bit "Not used": "PDF readers shall ignore this bit and PDF writers shall always set this bit to
1" — a sentence addressed to a writer and a reader, which a check of a file claiming part 2 does not
read in through section 6.2. The test builds its encrypted file by Algorithms 2 to 4
at revision 2 rather than holding a binary fixture.

## Consequences

7.16-t01-fail-a leaves the list. The restriction this reads is a requirement on the file under
the claim, not a restriction the reader is held to (`CLAUDE.md`'s restriction levels are untouched).
