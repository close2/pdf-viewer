# 2734 — Integers and truth values restated, and three classes read to their clauses

Lane 4, the PDF/A converter, in `pdf-viewer-lane4` on branch `round-2734` (`main` after 2729).

**A value restated as the same number or truth value (ADR 6077).** Round 2728's census of
`metadata/properties-use-known-schemas` held integers written `8.0`, `+2.0` or `256/1` and truth
values written `false` or `FALSE`. A decimal numeral whose fraction is all zeros names an integer,
and `True` or `False` in other letter case names the value its word does (ADR 4813's closed-choice
argument). `prepare::same_value` restates those two and nothing else; the read-back keeps each
only where the property is then inside its schema, and the row becomes
`Mechanical(Rewrite::ValueInItsTypesSpelling)`. A non-zero fraction names no integer, and a
quotient is the `Rational` notation of a type the property does not have, so both keep the
removal. The test failed first as `Unauthorised`. **Sources moved: 49**, all veraPDF fixtures at
their part 2 target. The converter's read-back and veraPDF pass every output.

**`annotations/flags-entry-present` (ADR 6078, Q2235).** Of 56 sources, 47 are fixtures whose
annotations carry an appearance. There every answer chooses: Print puts on paper what the file
keeps off it, removal takes the annotation off the screen, and optional content cannot keep it off
paper. A448 has chosen to ask. The six real files are links with no appearance and a visible
border. ISO 32000-2 Table 167 says the flag "shall be ignored" for such an annotation, so at part 4
`/F 4` states nothing the source did not. Building that would narrow A448 (ADR 4853's rule), so it
is Q2235: five sources at part 4, recommended yes at part 4 only.

**Forbidden actions and embedded files (ADR 6078).** 27 of 28 action sources are fixtures. The
real one launches a PDF, and `GoToR` would need a `/D` nobody named. No admitted action restates
any of them. Left as a candidate: three Isartor `ResetForm`s in files with no interactive form,
which reset nothing. Of 80 embedded-file sources, 11 embed a PDF. Converting one replaces the
producer's bytes, which is `derive`'s loss, and the loss stands.

**Ledger:** no row touched (ISO 19005's clauses are not the ledger's).

**Gates.** One `final.sh` over `-p pdf-archive-convert`: fmt 0, clippy 0, Windows lint 0, bins 0,
nextest 0 (1142 passed, 24 skipped; none against the manifest), `archive_corpus` 0, rustdoc 0,
conformance 0 (531) after the record's own gates line was written.

**Left, in order.** (1) Q2235's answer (five sources at part 4). (2) `ResetForm` with no
interactive form removed as costing nothing (three Isartor sources). (3) Q2229's answer. (4) The
language-identifier classes (26 at 2a, 15 catalog).
