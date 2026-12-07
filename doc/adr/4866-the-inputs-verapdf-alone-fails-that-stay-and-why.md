# 4866 — The inputs veraPDF alone fails that stay, and why each stays

Session 2582. Status: **accepted**. ISO 14289-1 and ISO 14289-2 as cited per row; ADRs 3581, 4609,
4642, 4651, 4688, 4734, 4755, 4767, 4822; `doc/questions/A2010`, `doc/questions/Q2080`.

## Context

Record 2577 left 35 inputs of the PDF/UA samples that veraPDF fails and the check passes, and one
the other way. Each was read against its clause, veraPDF's rule (its 1.30.3 profiles,
`PDFUA-1.xml` and `PDFUA-2-ISO32005.xml`) and the file's own outline, which states the test.
Twelve were rules owed and are built (ADRs 4861 to 4865). The rest stay, and a later round should
not re-read them without new text: an erratum, an answer, or a corrected corpus file.

## Decision

**(b) veraPDF reads more than the clause**, with the clause's words:

| inputs | veraPDF's rule | the clause |
|---|---|---|
| 7.1-t06-fail-a, 8.2.4-t02-fail-a | "A circular mapping shall not exist" | 7.1: "Standard tags … shall not be remapped"; `LI` mapped to `LI` is no other type, and ISO 32000-2 §14.7.3 NOTE 2 says circular chains "are explicitly permitted" (ADRs 4755, 4734) |
| 7.10-t01-fail-a, -b | every configuration's `Name`, always | 7.10 asks a `Name` "when both of the following conditions are true": the catalog's `/OCProperties` has a `Configs` entry holding at least one configuration; the files state none (ADR 4767) |
| 7.18.1-t02-fail-c | `Contents != ''` | "Any annotation that does not have a Contents key … shall have an alternative description"; the key is present |
| 7.18.6.2-t02-fail-b | `Alt` non-empty | "the optional CT and Alt keys … are required"; `/Alt [() ()]` is present |
| 7.18.7-t01-fail-c, -d | "non-empty F and UF" | 7.11: "shall contain the F and UF keys"; both are present |
| 7.2-t19-fail-a to -c | `L` holds only `L`, `LI`, `Caption` | ISO 32000-1 Table 336's `L` children are a "should" (ADR 4642) |
| 7.2-t42-fail-a, -t43-fail-a to -c | rows of equal width | part 2's "Tables shall be regular" read into part 1, which has no such sentence (ADR 4651) |
| 7.21.4.2-t01-fail-b | `CharSet` lists exactly the program's glyphs | "shall list the character names of all glyphs present in the font program"; a name listed beyond them is not forbidden |
| 7.4.4-t02-fail-a, -b, -t03-fail-a, -b | `H` and `Hn` never together | "Documents that are strongly structured may use numbered headings" (ADR 4609) |
| 7.7-t01-fail-b | `Alt != ''` | 7.7: "shall have an Alt attribute"; it has one (ADR 4865 for why 7.3 differs) |

**(c) a disagreement upstream**: 7.21.3.1-t01-fail-c and 8.4.5.3.1-t01-fail-c — the `Supplement`
comparison, left unread by the owner's `A2010` until the PDF/UA working group answers on
`pdf-association/pdf-issues#77` (no answer on 2026-12-07); veraPDF checks the PDF/A erratum's
direction, the parts print the other.

**8.2.5.26-t05-pass-e**, which veraPDF passes and the check refuses: no erratum touches Table
384's `Headers` sentence (#200 rewrites §14.8.4.8.3's search and keeps it; #794 is `Summary`
punctuation), and part 2 section 6.2 binds ISO 32000-2, so ADR 4822 stands; whether to ask the
corpus's authors is `doc/questions/Q2080`.

## Consequences

The list's length is what the PDF/UA walk prints; these rows are why it is not zero.
