# 4855 — The archive refusals that stay after ADR 4854, and why

Session 2581. Status: **accepted**, a census and its readings; nothing built here. Context: ADRs
4853 and 4854; records 2547 and 2577; `doc/todo/81`; the owner's "elegant remedy first, else a
stated loss" and "a company must archive every PDF it can see"; `doc/questions/A55` (derive never
a default), ADR 1099 (re-badging is invention), ADR 4815, Q2069.

## Context

Record 2577's walk refused 42 inputs at 2a, 38 at 2b and 2u and 44 at 4. Every class but two was
already a stated loss: the conversion names what goes and an `--authorise <loss>` or a profile
takes it, and the walk runs with nothing authorised. Of the two that were not, ADR 4854 answers
`fonts/symbolic-truetype-states-no-encoding` at 2b and 4 where nothing is lost, and
`annotations/flags-entry-present` stays the loss A448 keeps it — ADR 4853 names its cost where it
is nil, and Q2079 asks whether that case should decide itself. This record says why each other
class stays as it is.

## The classes that stay

| class (ISO 19005-2) | the inputs | why it stays |
|---|---|---|
| 6.2.11.6 at 2a and 2u | the `SegoeUI` form face of ADR 4854 | its `/WinAnsiEncoding` is what exempts it from 6.2.11.7.2's `/ToUnicode`; removed, it owes a map nothing derives (ADR 4854 section 2) |
| 6.3.2 flags | 12 inputs, 9 of them only `Link`s that mark nothing | A448: the Print bit is the profile's to write; the report names the nil cost (ADR 4853), Q2079 open |
| 6.3.1 subtype | `/FREETEXT` (a name ISO 32000-1 does not define; §7.3.5's names are case-sensitive) and `Screen` with a rendition | re-badging `/FREETEXT` as `FreeText` is the guess ADR 1099 fences; a `Screen` carries the media 6.3.1 and 6.5.1 forbid. Stated loss `forbidden-annotation`; `preserve` keeps a normal appearance on an appended page |
| 6.1.2 header at 2a | PDF 2.0 sources stating structure 2a cannot map | refused by name (ADR 4815); Q2069 is open and not decided here |
| 6.7.4 language at 2a | catalog `/Lang` of `p` and `p-pt` | not BCP 47 tags, and nothing in the file says what `p` meant; stated loss `language-identifier`, or `supply` |
| 6.3.3 `/N` only | check boxes whose `/D` streams differ from `/N` | the pressed look is artwork 6.3.3 does not admit; stated loss `appearance-states` |
| 6.3.2 flags | a `Highlight` stating `Hidden` | it draws; showing it or removing it are the two futures (ADR 1234) |
| 6.8 embedded file | a LaTeX source (`application/tex`) | this program makes no PDF/A of TeX; stated loss `embedded-file` |
| 6.5.1, 6.5.2 actions | JavaScript, an `/AA` | the behaviour is what the clauses forbid; stated loss `interactive-behaviour` |
| 6.2.11.7.3 PUA at 2a | `PDFUA-Ref-2-09_Scanned` | an `/ActualText` would be invented; refused by name |
| 6.2.8.3 JPX | `PDFUA-Ref-2-06_Brochure` | only the producer ranks its colour specifications; refused by name |
| 6.6.2 metadata | `PDFUA-Ref-2-04`, `-05` | a packet or property the schemas do not define; stated losses `metadata-property`, `metadata-packet` |

## The embedded PDFs

Outside the walk's population, five inputs embed `attachments.pdf` and four `file.pdf`; this
converter converts both to PDF/A-2b and PDF/A-2a with nothing lost (`scratch/agent/r2581/ef`).
Carrying that conversion in place of the producer's bytes is a *derived* file, and A55 says a
derive is never a default. An operator may name this program as the declared tool; building it in
as a tool needing no declaration is the owner's to ask for.
