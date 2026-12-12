# 2833 — A page output intent lifted to the catalog, a Normal blend mode dropped, and an unknown filter reported on its row

2026-12-12, `pdf-viewer-lane4`, branch `round-2833` (`main` after 2831), the PDF/A converter lane.
ADRs 6869, 6870 and 6871. ADRs 6872 to 6876 and Q2334 are unused.

- **A page output intent every page states** (ADR 6869). Where every page of a 2.0 source states one
  `/OutputIntents` array and the catalog none, the part-2 lowering writes it on the catalog and takes
  it off the pages: §14.11.5 reads a page under its own array, so every page reads the same. The
  prepared intent reads the lifted profile, and a lifted PDF/A entry naming it is not doubled.
  Otherwise the key stays refused with its reason (catalog states its own, a page states none,
  arrays differ, a page is no object). Seven of the eight sources are lifted and written at 2b, and
  veraPDF 1.30.3 passes all seven. `PDF 2.0 with page level output intent` keeps its refusal: its
  catalog states an intent of its own.
- **An annotation `/BM /Normal`** (ADR 6870) is taken off, as Table 166 paints an annotation stating
  none in `Normal`. Another mode stays refused, named. `6-2-9-t02-pass-c` is written and passes
  veraPDF; `t02-fail-c` (`/Multiply`) keeps its refusal. The header's `xmpMM:History` record names
  both restatements.
- **`UnknownFilter-PageContentStream`** (ADR 6871). Its content stream's dictionary closes with `>`,
  so the reader reads object 10 as §7.3.10's null (`object-unparsable`), and the filter reached
  section 5.1 alone. `stream-filters-are-standard` now reads the `/Filter` names in the bytes of
  each unparsable object. The converter refuses such an object on that row by its own sentence. At
  4, where the file was written with its content dropped, it is now refused there.
- Tests, each seen failing first: one validator unit test, four converter tests. veraPDF 1.30.3
  passes the three test outputs written. The limits §6, the mitigations and the repairs table
  name the change. The PDF/A walk's stages 1 to 5 and *The whole walk* were re-read whole, and they
  hold. Restamped. **Ledger:** no row moved. No owner audit file edited.

**Gates.** `final.sh` over round 2831's `-p` set, with fuzz (two `Rewrite` variants), the gates worker,
`archive_corpus`, the validator's `corpus`, the pack tests and the invoice with its veraPDF. A first run
failed nextest 1 (a part-2 assertion the lift moves, restated) and conformance 2 (an uncited quotation,
cited). The run on the final source, both stamps equal: fmt 0, clippy 0, bins 0, windows 0, nextest 0
(3036 of 3036), doc 0, fuzz 0, bins_gates 0, archive_corpus 0, archive_validator_corpus 0, pack 0, invoice
0, invoice_report 0, invoice_verapdf 0. nextest's failures equal `expected-failures-current.json`'s,
none. Conformance was 100, one of 540: this paragraph, unwritten. Rerun on the finished record:
conformance 0 (540 of 540).

**Left, in order.** (1) Q2332's answers. (2) Structure destinations (`/SD`, 4 sources) and the
singletons the file header still refuses, each read by its construct. (3) The 2.0 example's page
intent over a catalog intent: no restatement exists, so it stays refused unless the owner rules.
