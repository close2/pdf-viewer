# 6726 — Three outright classes, each stopping twelve or fewer, held to their clauses

Session 2815. Status: **accepted**. Context: ADR 6253 (whose consequences name these as the next
classes), ADR 5974 (the method), ADRs 2246, 2394, 2717 and 3582. Code: none changed. Tests:
`crates/pdf-archive-convert/tests/archive/outright_classes.rs` (two, new) and
`collections::tests::a_collection_this_reader_reads_keeps_its_refusal` (standing).

## The census

ADR 6253's ranking left these classes next, after the five it took: `fonts/cid-system-info-agrees-with-the-cmap`
(12 sources stopped), `fonts/font-programs-embedded` (11) and `fonts/cid-to-gid-map-present` (10);
`conformance/adheres-to-the-base-standard` (11) and `graphics/only-operators-the-base-standard-defines`
(10) are the fence, unchanged. The sources each class alone stopped were taken from the reports of
round 2756's run (round 2767's kept none), and the 33 were converted again on this round's base at
2b and at 4, each with `--report=json`. The counts belong to the run and are not restated here.

## The three classes

- **`fonts/cid-system-info-agrees-with-the-cmap`.** All twelve are veraPDF, Isartor and PDF/UA
  fixtures, and every one is refused by the sentence for a collection this reader reads. ISO
  32000-2 §9.7.3 makes the three entries the collection's identity, the clause as erratum #77
  corrects it is symmetric about registry and ordering, and restating the `CIDFont`'s entry where
  this reader reads it would change what a CID means (ADRs 2717, 3582). **Refuse**, unchanged.
- **`fonts/cid-to-gid-map-present`.** Two of the twenty conversions are now written (an absent
  entry in a 2.0-labelled fixture at 2b, which ISO 32000-1's default answers, ADR 2246). The rest
  state no entry in a file labelled PDF 2.0 at part 4, where Table 115 requires it and states no
  default, or **state a name of another spelling**: `/identity`, `/NoIdentity`, the empty name.
  Table 115 types the entry as a stream or the name `Identity`. ISO 32000-1's default answers an
  absent entry, not a present one; no edition says another name means the identity, and this
  reader draws nothing through one (`pdf_font::composite` refuses the map). Writing `Identity`
  would state a mapping neither the file nor its base document supplies. **Refuse**, now tested:
  `a_stated_name_other_than_identity_is_refused_at_both_parts_and_in_either_edition`.
- **`fonts/font-programs-embedded`.** Of the eleven sources, one is now written at both targets,
  and two are now stopped by other rows or by a loss nobody authorised rather than by this one.
  The rest are refused by four sentences: a composite font not embedded with no program named
  (eight conversions; §9.7.4.2's CID indexes the glyphs of the font that defined it, so no other
  face's are the ones named); a face in no format Table 124 files under the dictionary's own
  subtype (four); a face whose advance is more than section 6.2.11.5's thousandth of an em from
  the page's width, whose licence forbids restating it (two); an encoding that could not be read
  (two). **Refuse**, each by its sentence. The composite case on a page with other extractable
  text is now tested at both parts, where it meets the photograph's refusal (ADR 2394):
  `a_composite_font_not_embedded_is_refused_at_both_parts_with_nothing_authorised`.

## Consequences

- No class moves to `carry` or `discard`: each refusal is the clause's, and no remedy writes only
  what the file states.
- Below these, the outright classes are the fence, a target's own exclusions and the write-mode
  disagreement (ADR 6301), each with its sentence; the next not yet re-read are
  `graphics/separations-of-one-name-agree` and
  `graphics/device-cmyk-needs-a-default-a-blending-space-or-a-cmyk-output-intent`.
- A fresh full census is owed before the next ranking: round 2756's reports predate every
  converter change since.
