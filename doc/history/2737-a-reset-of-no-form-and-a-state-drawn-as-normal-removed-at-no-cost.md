# 2737 — A reset of no form and a state drawn as normal removed at no cost

Lane 4, the PDF/A converter, in `pdf-viewer-lane4` on branch `round-2737` (`main` after 2734).

**A `ResetForm` in a document with no interactive form (ADR 6101).** §12.7.6.3 resets fields of
the document's interactive form, Table 241 resets all of them where `/Fields` is omitted, and
§12.7.3 makes that form the dictionary the catalog's `/AcroForm` names. With none, the action sets
nothing. `actions::met_by_resetting_nothing` makes the row mechanical where every place is a
`ResetForm` with no `/Fields` and the catalog names no form. A `/Fields` entry or a form keeps
the Ask. The test failed first as `Unauthorised`. **Sources moved: 3** (Isartor
`6-6-1-t0{1,2,3}-fail-d`, each at 2b, 2u, 4 and 4e).

**A rollover or down appearance that is `/N` again (ADR 6103).** Table 170 defaults `/R` and `/D`
to `/N`. Where each removed entry is `/N`'s object, or a stream with `/N`'s dictionary and raw
bytes, or a state subdictionary so equal, a reader draws what it drew before, and
`met_by_the_normal_again` makes the row mechanical. The test failed first. **Sources moved: 2**
(veraPDF `6-3-3-t02-fail-a`, parts 2 and 4, each at 2b, 2u, 4 and 4e). The other 20 differ in
artwork and keep the loss. `a_rollover_appearance_goes_only_with_authorisation` named `/N`'s own
object as `/R` and `/D`, which loses nothing; its fixture now draws different artwork there.

**Language identifiers (ADR 6102).** All 41 sources were censused. RFC 3066's grammar admits either
letter case, so a case variant never fails. Its one separator is the hyphen. The six real files
end `EN-GB` or `DE` with a NUL byte (ADR 2066's case). The fixtures name no language by the
grammar (`15-HR`, `-pt`, `portugues-pt`, `az/Latn`, Cyrillic). None is a respelling the grammar
defines, so the loss stands everywhere.

**Image interpolation (ADR 6102).** §8.9.5.3 calls the entry a hint for "a smooth transition between
adjacent sample values". An image whose samples are all equal loses nothing. Nine of 20 sources
hold such images, but each also holds a non-uniform one, so building it would move nothing. The
loss stands.

Every moved source and test artifact passes our read-back and veraPDF 1.30.3. **Ledger:** no row.

**Gates.** One `final.sh` over `-p pdf-archive-convert`: fmt 0, clippy 0, Windows lint 0, bins 0,
nextest 0 (1146 passed, 24 skipped; none against the manifest), `archive_corpus` 0 (8), rustdoc 0,
conformance 0 (531) after the record's own gates line was written.

**Left, in order.** (1) Q2235's answer (five sources at part 4). (2) Q2229's answer. (3)
`annotations/subtype-defined-in-iso-32000-1` (22 alone) and `actions/no-additional-actions-dictionary`
(12), by the same question.
