# 5821 — The converter's outputs judged twice: a command, and its first reading

Session 2702. Status: **accepted**.
Context: `CLAUDE.md` principle 5; ADR 2652 (`tools/verapdf-census.py`); ADR 0947 (an output is
written only where it conforms again); `doc/pdfa-blocking-issues.md`'s table of rulings.

## Context

The corpus gate holds this tree's validator to the verdicts veraPDF's authors intended for
*source* files. `tools/verapdf-census.py` puts the real producers' census outputs through veraPDF
alone, from inside a `pdf-transform` test. No command asked both validators about every file the
converter writes, at every target, through the converter's own entry point.

## Decision

1. **`tools/archive-cross-check.py <work>`** builds `quorra-transform` (release, with its workers)
   and `pdf-archive`'s `judge` example, taking their paths from cargo's own report (trap 15). It
   converts every PDF under `doc/corpora` and `doc/veraPDF-corpus` at all six targets
   (`quorra-transform archive <in> --to <t> -o <out>`, each run under a wall-clock timeout and an
   address-space limit), judges every output with `pdf_archive::check` (`examples/judge.rs`) and with
   veraPDF through `verapdf-census.py`'s own bounded runner, and prints the disagreements **by row**:
   a veraPDF rule whose clause no row this tree failed is near, and a row this tree failed that no
   veraPDF rule is near. A rule on a clause this tree names as unchecked is marked apart.
   `--stage report` re-prints from the files a run left.
2. **Neither verdict is the answer.** Each disagreement is read against the clause, and the ruling
   goes in `doc/pdfa-blocking-issues.md`'s table, which already holds this tree's rulings on
   veraPDF's objections to census outputs.

## The first reading (this round, `main` d5489f08d plus this round's change)

20 466 conversions: 10 170 written (exit 0), 10 200 refused by name (exit 4), 96 the file defeated
(exit 2; sixteen sources at every target). This tree judged all 10 170 conforming, as ADR 0947
requires. veraPDF: 10 086 compliant, **76 not**, 8 unanswered. This tree failed nothing veraPDF
passed. The 8 unanswered are two hand-built sources (`T02-03_001_page-object-no-type`,
`_002_page-object-wrong-type`) at four targets each, which veraPDF cannot parse: the converter
copies a page object whose `/Type` is absent or wrong, which ISO 32000-2 Table 31 requires — a
converter question for lane 4, and no PDF/A clause this tree's rows hold.

| rule veraPDF fails | outputs | what it objects to (veraPDF's failed check, read in the output) | standing |
|---|---|---|---|
| 2: 6.2.11.7.2-1 | 16 | a Type 3 font with no `/ToUnicode`; a `/ToUnicode` not covering a shown code | open |
| 2: 6.2.11.4.2-1 | 8 | `/CharSet` against the program, `.notdef` the difference | ruled: veraPDF's (`facct2025-final168`) |
| 4: 6.2.5-6, 2: 6.2.5-6 | 8, 6 | a type 5 halftone's Red/Green/Blue members with no `/TransferFunction` | open |
| 2: 6.2.11.5-1 | 6 | a `/minus` width; a Type 3 width against `d1` | ruled for `/minus`: veraPDF's (`AIAA-2005-6173-712`); the Type 3 one open |
| 2: 6.9-1 | 6 | an optional content configuration's `/Name ()` | open |
| 2: 6.6.2.3.2-1, 6.6.2.3.3-1, 6.6.2.3.1-1, -2 | 5, 4, 2, 2 | extension schema contents and prefixes | open |
| 4: 6.9-1 | 4 | an embedded file stream with no `/Subtype` at 4 | open |
| 2 and 4: 6.2.2-1 | 2, 2 | `029016`'s inline image samples read as operators | ruled: veraPDF's |
| 4: 6.2.4.3-3, -2 | 2, 1 | a Type 3 glyph's `k` under the page's `/DefaultCMYK`; a 3D stream's `/ColorSpace /DeviceRGB` | open |
| 4: 6.2.4.2-3 | 2 | the output intent's profile also a `DeviceN` `/Process` space | open (checked in part here) |
| 2: 6.2.11.7.3-1, 6.7.3.4-1 | 1, 1 | a private-use `/ToUnicode` value with no `/ActualText`; `/S /Artifact` with no role map | open |
| 4: 6.7.2.1-5 | 1 | a metadata stream in UTF-16BE | open (checked in part here) |

## Consequences

Three rules are ruled by the table's earlier readings and one in part; fifteen wait for the clause. Each open one
is a validator question first: where the clause decides against this tree, the row owes a test
that fails first; where it decides against veraPDF, the table records it.
