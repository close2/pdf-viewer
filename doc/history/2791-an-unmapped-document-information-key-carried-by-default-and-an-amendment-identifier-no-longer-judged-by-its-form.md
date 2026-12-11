# 2791 — An unmapped document-information key carried by default, and an amendment identifier no longer judged by its form

2026-12-11, `pdf-viewer-lane4`, branch `round-2791` (`main` after 2786), the PDF/A converter lane.
ADRs 6533, 6534 and 6535; ADRs 6536 to 6540 and Q2292 unused.

- **A2257, carried by default** (ADR 6533). ISO 19005-4 section 6.1.3's two rows answer `unmapped` with
  `carry` where nothing states one: no row at the site (no profile, or one silent there) and a row
  silent on the key. `stop` is taken only where stated; `as-shown`, `as-if-printed` and
  `only-metadata-loss` keep `discard`; a value `carry` cannot carry as stated keeps its refusal. The
  report's sentences name the default, `ConfigError` lists `carry`, and the default is the owner's
  choice, recorded as one. `a_run_stating_no_answer_carries_a_key_table_349_does_not_define` failed first.
- **Conversions moved**, over the 29 real sources ADR 6253 named, at 4, 4f and 4e: all 87 refused on
  this base. With no profile 38 are written (18, 1, 19); at 4 the other 11 are two on ADR 2748's
  ModDate row and nine on a loss nothing authorised. Under `state-every-loss` less its two `unmapped`
  lines, 55 (27, 1, 27), the answer's 27; veraPDF 1.30 `--flavour 4` finds all 27 at 4 compliant.
- **`metadata/identification-amendment-form` unchecked** (ADR 6534). Part 2's section 6.6.4 and part 4's
  section 6.7.3, read whole: the form binds a file that conforms to a version an amendment or a
  corrigendum defines, and the subclause's last paragraph says the identification values do not by
  themselves determine conformance, so a stated identifier does not bring a file under the sentence.
  Part 4's Table 2 states no such property. The predicate and `malformed_amendment_identifiers` are
  gone, and the corpus ruling on 2b `6-6-4-t01-pass-b` is retired. The converter's answer goes with
  them: the loss `amendment-identifier`, its rewrite, the cut, the report's list and three profiles'
  `discard` rows. `a_stated_amendment_identifier_is_not_judged_by_its_form` failed first.
- **`default_rgb::draws_in_rgb`** (ADR 6535): round 2785's note held. A 3D stream's `DeviceRGB` now
  counts under part 4 alone; the unit test failed first, at its part 2 assertion.
- No class is logged or mapped, so no fixture census is owed. **Ledger:** no row moved (§14.3.3
  `implemented`, §13.6.3 `out-of-scope`). No owner audit file edited.
- **Teaching.** The PDF/A walk whole and its Stages 1 to 5 re-read and stamped; the invoice's figures
  corrected to 148 met, 156 held and twelve not checked (the form row); veraPDF 2b: compliant.

**Gates.** `final.sh` over `-p pdf-archive -p pdf-archive-convert -p quorra-transform` (the last for its
help text, which named the retired loss), with the fuzz check, the gates worker, `archive_corpus` and the
validator's `corpus`. First run, stamps equal: fmt, clippy, bins, the Windows lint, rustdoc, fuzz and the
gates worker 0; nextest 1742 of 1742, failed 0 and expected 0 against `expected-failures-current.json`;
`archive_corpus` 8 of 8; the validator's corpus 0; conformance 100, 538 of 540: this paragraph stated no
status, and `NOT_HISTORY` still listed the deleted cut's comment. Both fixed, the whole script runs again
on the final source; its statuses are in the round's report.

**Left, in order.** (1) Whether a conversion restates a source's `pdfaid:amd` or `pdfaid:corr` with
its own claim (ADR 6534). (2) ADR 6253's next outright classes, each stopping twelve or fewer.
