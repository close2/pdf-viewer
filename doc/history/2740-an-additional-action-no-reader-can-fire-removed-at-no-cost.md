# 2740 — An additional action no reader can fire, removed at no cost

Lane 4, the PDF/A converter, in `pdf-viewer-lane4` on branch `round-2740` (`main` after 2737).

**An `/AA` key its holder does not define (ADR 6125).** ISO 32000-2 §12.6.3's Tables 197 to 200
give each kind of holder its trigger keys. A key outside its holder's table names no event, so no
reader performs it. `actions::fires_at` reads the tables, reading a widget with Table 199 as well.
`met_by_triggers_that_never_fire` makes both `/AA` rows mechanical where no key taken fires. Of the
12 sources, 9 hold a widget's `/E`, `/Fo` or `/PI`, or a page's `/O`, each a `GoTo` that fires,
and keep the loss. The test failed first as `Unauthorised`. **Sources moved: 3** (veraPDF
`6-4-1-t01-pass-b` at 2b, 2u and 2a; `6-6-3-t01-pass-c` and `-pass-d` at 2b and 2u).

**Annotation subtypes (ADR 6126).** Of 22 sources, 13 carry 3D artwork or media and 6 carry text
or a title, so the loss stands. Three give a reader only their normal appearance at `/F 4`: Isartor
`6-5-2-t01-fail-c`'s private subtype and two Screens with no action. Table 167 draws an unknown
annotation by its appearance, and ADR 1123's relocation keeps that appearance on the page. It runs
only under `preserve` today, so the loss stands until relocation is the default for such a
population. That is a change to the composition, not to a decision, and it is left for the next round.

**Extension container fields (ADR 6126).** 16 of 18 leave out a field the file states nowhere.
Isartor `6-7-8-t02-fail-b` writes its fields in another namespace, which the XMP model reads as
other properties. `6-6-2-3-3-t05-pass-a` is ADR 0931's reading. The loss stands for all 18.

**`fonts/to-unicode-present` (ADR 6126).** All 81 were counted: 60 have a name in neither list
(ADR 5974), 11 a code selecting its glyph without a name, 9 a composite font outside the
registered collections, and 1 a substituted font. §9.6.5.4 selects a TrueType glyph by name only
under a named Roman encoding or a nonsymbolic flag, and no refused font has either. Nothing new
is derivable, so every refusal stands.

Every moved source and all four test artifacts pass our read-back and veraPDF 1.30.3.

**Ledger.** §12.6.3 was `implemented` and stays so; its note names the case.

**Gates.** One `final.sh` over `-p pdf-archive-convert`, with the Windows lint and
`archive_corpus -- --ignored` added, as the brief's gates line says. Its stage exits are in the
commit message. The two new tests passed 2/2 before it.

**Left, in order.** (1) Relocation by default for an appearance-only population, refusing the
appended-page fallback: 3 sources at 2b and 2u. (2) Q2235's and Q2229's answers.
