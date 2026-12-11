# 6439 — Judging a font program against its own format takes three validators and the texts they cite

Session 2779. Status: **accepted**. Context: ADR 3566, which kept this row unchecked when the repair
log's font classes were mapped to rows; ADR 5637, whose `unjudged` names the programs a verdict did
not judge; ADRs 2327 and 2343, for which the TrueType and OpenType texts were read online. Clauses:
ISO 19005-2 section 6.2.11.2; ISO 19005-4 section 6.2.10.2; ISO 32000-2 §9.9 and Tables 124 and 125.

## The row, and the texts it hands the question to

`fonts/font-programs-conform-to-their-own-specifications` holds every embedded font program to the
base standard's font clauses and to the format specifications those clauses refer to. ISO 32000-2
§9.9's Table 124 names that text by the key a program is filed under and, under `FontFile3`, by the
`Subtype` Table 125 makes the stream state:

| filed under | the program conforms to |
|---|---|
| `FontFile` | Adobe Type 1 Font Format, and/or Adobe Technical Note #5015, the Type 1 Font Format Supplement |
| `FontFile2` | the TrueType Reference Manual, carrying the tables the row lists |
| `FontFile3`, `Type1C` or `CIDFontType0C` | Adobe Technical Note #5176, the Compact Font Format Specification, whose Type 2 charstrings Technical Note #5177 defines |
| `FontFile3`, `OpenType` | ISO/IEC 14496-22 |

None of them is on this disk. The Manual, and OpenType 1.9.1's font file chapter read as evidence
for ISO/IEC 14496-22, were read on their publishers' sites and not kept (`doc/third-party-data.md`);
Technical Notes #5176 and #5177 and the two Type 1 texts are cited by ADRs (2610 among them), and
`doc/third-party-data.md` catalogues none of them.

## What is judged of a program already, and why none of it is this row

Rows with sentences of their own read the program for what the part asks beside its format:
`fonts/font-programs-filed-by-their-format` (the key and `Subtype` against the bytes, the tables
Table 124 requires of a `glyf` program, and a Type 1 program's three portions as Table 125 measures
them, through `crate::type1_sections`); `fonts/compact-font-reals-state-a-number` (one piece of
Technical Note #5176's DICT grammar); `fonts/font-programs-embedded` (a program the loader refused
whole); and the rows that hold a program against its dictionary —
`fonts/charset-lists-every-glyph-in-the-program`, `fonts/cidset-lists-every-cid-in-the-program`,
`fonts/widths-agree-with-the-program`, `fonts/vertical-metrics-agree-with-the-program`,
`fonts/embedded-programs-define-every-glyph-shown` and
`fonts/non-symbolic-truetype-program-maps-every-code`. The repair log's font classes
(`crates/pdf-archive/src/repairs.rs`) are faults `pdf-font` repaired so as to draw, and ADR 3566 kept
them off this row because an implemented row would claim a validator the log is not.

`pdf-font` reads all three formats to draw from them: it reads what a glyph needs and reports what
it could not use. That tolerance is the right shape for a renderer and the wrong one for a verdict.

## What a check would take

Three readers whose product is the verdict. Each reads the whole program — every table, every
glyph, shown or not — and names each departure from its text as a typed fault carrying the text's
section, where a renderer's reader stops at what it can use.

1. **sfnt** (`FontFile2`, and `FontFile3` `OpenType`): the offset table and the table directory —
   tags in order, each table inside the program, each checksum and `head`'s `checkSumAdjustment` —
   then every table the program carries, read whole against its own format: `cmap`'s subtables in
   each of their formats, `hmtx` against `hhea`'s count, `loca` against `maxp` and `head`'s index
   format, each `glyf` description consumed exactly and its composites resolving without a cycle,
   and `name`, `post` and `OS/2` in their versions. The instruction streams (`fpgm`, `prep` and each
   glyph's) are the hard part: only an interpreter of the TrueType instruction set judges them. An
   `OpenType` program's `CFF ` table is the second validator's. `pdf-font` reads sfnt through
   `read-fonts` and `skrifa` (`doc/stack.md`), and what those libraries accept is their reading,
   which principle 5 makes evidence: the validator reads the bytes against the text, and shares
   their parsing only where what they accept is what the text allows.
2. **CFF** (`Type1C`, `CIDFontType0C`): the header and the INDEXes after it (Name, Top DICT, String,
   Global Subr) with their offsets inside their data; each DICT operator's operands against that
   operator's entry; the charset and the encoding in each of their formats; for a CID-keyed font the
   `ROS` first, FDSelect, and the Font DICT INDEX with a Private DICT each; and every charstring
   interpreted to its end under Technical Note #5177 — the argument stack's limit, the hint and mask
   counts, the subroutine bias and nesting, the optional width.
3. **Type 1** (`FontFile`): the clear-text portion as the PostScript the format prescribes, with its
   font dictionary's required entries; the encrypted portion decrypted under eexec, and its Private
   dictionary's entries; every CharString decrypted under its own key and interpreted — `hsbw` or
   `sbw` first, `seac`'s components, `callothersubr`'s flex and hint replacement, and what Technical
   Note #5015 adds where the program uses it; and the fixed-content portion where `Length3` says it
   was included.

Three things bind all three. **A budget**: interpreting every glyph is the cost a CJK program makes
large, and a program past its budget is named as not judged, the way ADR 5637 names one today.
**Evidence stays evidence**: veraPDF's font rules, or a sanitiser's, agree or disagree with the
reading, and neither defines a fault. **Where it lives** — `pdf-font` beside the readers, sharing
their table and INDEX parsing but never their repairs, or a crate whose one responsibility is the
verdict — is the building round's ADR, not this one.

## Decision

The row stays `Unchecked`, and its reason points here. None of the three starts in this round: its
brief took the cheapest real rows, and one format's validator is a round or more of its own.

The order when the work starts:

1. **The texts.** Technical Notes #5176, #5177 and #5015, Adobe Type 1 Font Format and the TrueType
   Reference Manual held and catalogued in `doc/third-party-data.md`, and the owner's word on
   whether OpenType 1.9.1 stands for ISO/IEC 14496-22 until that is held — asked then, not now.
2. **One format at a time, as rows of their own.** Each increment is a row claiming exactly what it
   checks, as `fonts/compact-font-reals-state-a-number` does. This row becomes `Implemented` when
   all three formats are judged whole and not before, for ADR 3566's reason.
3. **Which format first** is decided by the corpus's count of programs under each key and
   `Subtype`, counted when that round starts and not written here.

## Consequences

- The row's reason cites this ADR, so the report's line for it leads to what closing it costs.
- `pdf_archive::unjudged` keeps naming, per file, the programs no validator read.
