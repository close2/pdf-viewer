# 5775 — The sieve's last twelve rows, and a *General* heading compared with its parent

Session 2696. Status: **accepted**.
Context: ADRs 5709, 5741; ISO 32000-1:2008, 12.7.3.1 and 12.7.4.1; ISO 32000-2 §12.7.4.1.

## Context

ADR 5741 left twelve rows the sieve lists as differing, all of corpus reach 0: the two embedded
file rows, the hexadecimal-string row, seven of section 6.2.11.2's font-dictionary rows, the CFF
reals row and the signature's CMS row.

## Decision

1. **Each was read in both editions** and entered in `editions::READ_IN_BOTH`. No verdict moved.
   Closest calls: the CFF reals row (ISO 32000-1:2008's Table 126 says the program is in CFF "as
   described in" Technical Note #5176, where ISO 32000-2 says "shall conform"; a real with no digit
   is no number either describes); `cidfonttype0-glyphs-selected-by-cid` (2008's Table 117 also keeps
   `/CIDToGIDMap` to Type 2 CIDFonts, a wider ground no row judges yet).
2. **A cited number had moved without a `SHIFTS` row.** ISO 32000-2's 12.7.4.1 is *General* of
   *Field dictionaries*; ISO 32000-1:2008's 12.7.4.1 is *General* of *Field Types*, and the field
   dictionaries' *General* there is 12.7.3.1. The titles agree, so the citation test passed and the
   sieve compared the wrong clauses for the signature row. The test now prefixes a *General* title
   with its parent's; it failed first on exactly this number, and the row `12.7.4.1 → 12.7.3.1` is
   added. The signature row was read against 12.7.3.1.

## Consequences

`python3 -B tools/pdfa-editions.py --count`: differ 0, uncited 14 (ADR 5741's reasons). Reopened by
a row whose verdict a reading in ISO 32000-1:2008 would move, or by a cited *General* the test
finds under another parent.
