# 6534 — A stated amendment or corrigendum identifier is not judged by its form

Session 2791. Status: **accepted**. Context: ADR 6389 (the ruling on 2b `6-6-4-t01-pass-b`,
`AmbiguousSoTheirs`, which left this row and the converter's answer to lane 4), ADR 1246 (the
converter's cut, retired here), ADR 2455; `CLAUDE.md` principle 5. Code:
`crates/pdf-archive/src/table/metadata.rs` (the two section 6.6.4 rows),
`crates/pdf-archive/tests/corpus.rs`, and in `pdf-archive-convert` the decision table,
`rewrite.rs`, `prepare/metadata.rs`, `report.rs`; three shipped profiles. Test:
`table::metadata::tests::a_stated_amendment_identifier_is_not_judged_by_its_form` (failed first).

## The reading

ISO 19005-2 section 6.6.4, read whole. Table 8 names `pdfaid:amd` and `pdfaid:corr` the optional
amendment and corrigendum identifiers, each an open choice of text. Two sentences give a value's
form, the number and the year separated by a colon, and each states a condition: that the file
conforms to a version of ISO 19005 defined by an amendment (or a corrigendum) to a part. The
subclause's last paragraph says the values of the identification properties, these two named among
them, do not by themselves determine conformance, which clause 5 determines.

So the form binds a file that conforms to such a version, and stating the property does not
establish that it does: the last paragraph says exactly that of these values. Nothing else in the
file says which version it was written against, which is why the presence row
(`metadata/identification-amendment-and-corrigendum`) was already unchecked. The form row read a
stated property as the file naming the amendment it conforms to; the sentence's condition is on
the file's conformance, not on what the file states. ADR 6389 left this undecided, and the last
paragraph, read against the condition, decides it: a stated value does not bring the file under the
sentence.

ISO 19005-4 section 6.7.3, read whole: Table 2 states no `amd` or `corr`. Its `pdfaid:rev`, required,
is the four-digit year of the dated revision the file conforms to, and its own row is unaffected.

## Decision

- `metadata/identification-amendment-form` is `Unchecked`, its reason the reading above, and its
  `asks` states the condition. The presence row's reason no longer says a stated value is checked.
- `identification_amendment_form`, the public `malformed_amendment_identifiers` and
  `numbered_and_dated` are removed.
- The corpus ruling on 2b `6-6-4-t01-pass-b` is retired, since the file is no disagreement now.
  `Ruling::AmbiguousSoTheirs` stays, unused, as `SpecAgainstUs` does: the three rulings are the set.
- **The converter's answer goes with the judgement**, because nothing is changed that no failed
  requirement asked for (ADR 0947): `Loss::AmendmentIdentifier` (`amendment-identifier`),
  `Authorisations::amendment_identifier`, `Rewrite::AmendmentIdentifierRemoved`, the cut
  (`prepare_amendment`), its link in the chain of packet editors and the report's
  `removed_amendment_identifiers` are removed, and so are the `discard` rows `as-shown`,
  `as-if-printed` and `only-metadata-loss` stated at the site. A source's stated identifier crosses
  as its producer wrote it.

## Consequences

- A part 2 conversion keeps a source's identifier of any form. The row does not judge it, and veraPDF
  passes `6-6-4-t01-pass-b`, which agrees with this reading rather than defining it.
- A converted file that carries a source's identifier into a claim of another part is not judged
  either. Whether the converter should restate it with the claim it writes is not decided here.
