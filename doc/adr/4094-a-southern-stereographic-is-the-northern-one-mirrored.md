# 4094 — An oblique stereographic centred south of the equator is evaluated as the northern one mirrored

Session 2414. Status: **accepted**; supersedes ADR 1587's refusal of the southern centre. Built in
`crates/pdf-model/src/geospatial/projection.rs` (`stereographic_hemisphere`). Context: review 2391
Y15, Guidance Note 7-2 v74 section 3.6.1.1.

## Context

ADR 1587 refused the southern centre because the Note's sentence was "not precise enough to evaluate
without an example". Read again in v74:

> For stereographic projections centred on points in the southern hemisphere, the signs of E, N, λO
> and λ must be reversed in the equations above.

Taken literally, the sentence reverses four quantities. The formulas are odd in `λ – λO` through `E`
and even through `N`, so reversing E, λO and λ cancels out. Reversing N alone sends the centre's
southern neighbours north of it on the grid. The literal reading therefore cannot be what is meant.

## Decision

The sentence is read as the reflection in the equator it describes. For a centre at φO < 0, the
equations are evaluated for the northern mirror, φO and φ reversed, and N is reversed. The reverse
negates N, evaluates the northern case and reverses the latitude. The longitude is untouched, since
the E, λO and λ reversals cancel. This is written down as a reading of the sentence, not as a
derivation.

Evidence that the reading is right: the section's forward formulas are already exactly odd in N
under that reflection (`w → 1/w`, `c → 1/c`, `χ → –χ`). A check of the unmirrored reverse formulas
against their own forward closes, within 1e-7°, at every one of over 13 000 sampled points for each of φO = –33° and –70°. The
mirror therefore agrees with a direct evaluation everywhere it was tried. The test is the finding's
own: GRS 1980, φO = –33°, λO = 18°. The grid point of 34°S 19°E is that of 34°N 19°E about +33° with
N negated, and four southern points close their round trip within ADR 1587's half a thousandth of a
second.

## Consequences

No refusal is left in the oblique stereographic. No carried EPSG system has a southern centre (its 16
conversions all state a non-negative 8801), so only a WKT string reaches this case.
