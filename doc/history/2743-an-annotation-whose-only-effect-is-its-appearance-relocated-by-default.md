# 2743 — An annotation whose only effect is its appearance, relocated by default

Lane 4, the PDF/A converter, in `pdf-viewer-lane4` on branch `round-2743` (`main` after 2740).

**The boundary (ADR 6149).** The ratified amendment, *clause-driven relocation of producer-written
appearance streams*, is a test on the construction: a clause requires the move, and that clause
fixes where the marks go. It does not say who asks for it, so it admits a default, provided the
construction stays exactly the ratified one. ADR 1123's appended-page fallback moves the marks off
the producer's page, which is a loss of its own, so the default never takes it. Where any mark
would take it, the default is not taken and the loss stands. No question was owed.

**"Only effect", by the clauses.** The subtype is a Screen (§12.5.6.18 plays media only through
Table 190's `/A` and `/AA`) or one Table 171 does not name (Table 167's Invisible flag draws it by
its appearance). It states only Table 166's identifying entries. Its `/AP` is one `/N` stream. Its
`/F` sets Print and none of the flags that change the drawing. The default applies where nobody
answered the site: no `preserve` row, and `forbidden-annotation` not authorised. Every annotation
the removal takes must pass. `relocated_by_default::applies` gates the composition, and
`met_by_the_relocation` makes the four subtype rows `Mechanical`. The test failed first as
`Unauthorised`. **Sources moved: 3**, each at 2b, 2u, 4 and 4e (Isartor `6-5-2-t01-fail-c`, veraPDF
2b `6-3-1-t01-fail-d`, veraPDF 4 `6-3-1-t01-fail-b`). The other 19 keep their loss. At 4f the three
stop on the target's own embedded-file row.

**The next class (ADR 6150).** `annotations/printable-and-visible`, 13 sources, was read by the
same question. Twelve lose a mark, text or a field. The one candidate is veraPDF part 4
`6-3-2-t02-fail-b`, a Hidden Line with nothing but its appearance. Table 167's Hidden flag says
"do not render the annotation or allow it to interact with the user", but §12.6.4.11's hide action
and, at part 4, JavaScript can clear it. Building it needs the action walk to show that nothing in
the output can. It is left for the next round.

Every moved source and both test artifacts pass our read-back and veraPDF 1.30.3.

**Ledger.** §12.5.6.18 was `implemented` and stays so. Its row now names the module and the test.

**Gates.** One `final.sh` over `-p pdf-archive-convert`, with the Windows lint and `archive_corpus`:
fmt 0, clippy 0, Windows lint 0, bins 0, nextest 0 (1151 passed, 24 skipped; none against the
manifest), `archive_corpus` 0, rustdoc 0. Conformance failed 1, this paragraph without its exits.

**Left, in order.** (1) The hidden Line (ADR 6150): one source at 2b, 2u, 4 and 4e, after a reading
of what can clear Hidden. (2) Q2235's and Q2229's answers.
