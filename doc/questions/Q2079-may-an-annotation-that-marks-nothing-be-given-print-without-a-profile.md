# Q2079 — May an annotation that marks nothing be given Print without a profile?

Source: round 2581, ADR 4853; `doc/questions/A448`.
Status: **open.**

## Where it stands

A448 keeps `annotations/flags-entry-present` a loss to authorise on a run with no profile: writing
`/F 4` into an annotation that states no `/F` contradicts the file's own "never print" (Table 167),
which is the profiles' decision. Round 2581 classifies the case where every annotation the rewrite
touches makes **no mark** — a `Link` with no appearance dictionary whose border ISO 32000-2 Table
166 or Table 168 makes a width of 0, or whose `/C` is the empty array ("No colour; transparent")
— and the report now says so beside the loss. The loss is still asked for. On the PDF/UA corpus
that case is 34 of the 40 inputs the site refused at 2b; authorised, veraPDF passes every output.

## The question

Should that case decide itself — Print written without asking, because nothing printed or shown
changes — or does A448's reason (the file's statement, not what prints) keep even a mark-less
annotation's Print bit with a profile? The build is ready behind one match arm in
`archive/decision.rs`'s `answer_of`, routing the loss to `Mechanical` where
`FlaglessAnnotations::MarkNothing`; it is not written until the owner answers.

## Recommendation

**Let it decide itself.** The clause is met by its own words, a company archiving under
`refuse-any-loss` finds its copies printing exactly what the originals did, and 34 inputs convert
that are refused today. The alternative keeps the sentence in the report as the whole change.
