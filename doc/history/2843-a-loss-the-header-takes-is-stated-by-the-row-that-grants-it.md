# 2843 — A loss the header takes is stated by the row that grants it

2026-12-12, `pdf-viewer-lane4`, branch `round-2843` (`main` after 2839), the PDF/A converter lane.
ADR 6949. ADRs 6950 to 6956 and Q2344 are unused.

- **The part 2 `/HTO` on the appended page** (ADR 6949). The page's halftone entries were read off
  the rows the input fails, and the `/HTO` row binds only at part 4, so `no-data-loss` and
  `state-every-loss` took the loss `halftone` with no entry. Now `config::row_stating` finds the
  row that grants a loss and states it, by the reading `authorisations` grants it by, and each key
  the lowering takes off at such a loss is a halftone entry like that row's: one per object, under
  `file-structure/file-header`, with the granting row's *tried before*. `GraphicsEntry` carries
  the requirement beside the row it is worded by. The page reads the header's decision from its
  two conditions (`lowered_at_a_loss`), which `unmapped-structure-type`'s entry now reads too.
- **No page composed**: the header is answered as at the row (`header_as_stated`): handed to
  `discard` with the composition's sentence in `unstated`, or refused where no next step follows.
- **Both profiles, both levels**: a 2.0 source drawing in `DeviceRGB` is written at 2b and 2u with
  the page listing graphics state 6 0, `Entry removed: HTO`, `[0 1]`, page 1, and the key read off
  the written graphics state is gone. veraPDF 1.30.3 passes both 2b outputs. A source with no
  output intent for the page goes to `discard` and says why.
- **The other losses** (item 2): the header takes no other loss a row grants —
  `unmapped-structure-type` is the profile's own key (ADR 4942), and `/SD`, `/UseBlackPtComp
  /Default` and `/DestOutputProfileRef` cost none. The rows whose loss each document decides
  (`decision::conditional`'s `PerDocument` sites) still pass `append-statement` over for
  `discard` with `A_LOSS_DECIDED_PER_DOCUMENT`: their losses come from the preparation, after the
  page. Not routed; the next question for this page.
- Tests: two in `tests/archive/statement.rs`, each seen failing on main first. The conversion
  limits §6, the mitigations and `lowering.rs` name the change; ADR 6917's status points here. The
  PDF/A walk's stages 1 to 5 and *The whole walk*, re-read whole, hold and are restamped.

**Gates.** `final.sh` over round 2839's `-p` set, with fuzz, the gates worker, `archive_corpus`, the
validator's `corpus`, the pack tests, the invoice with its veraPDF, and the new test's two 2b outputs
through veraPDF (added). One run on the final source, both stamps equal: fmt 0, clippy 0, bins 0,
windows 0, nextest 0 (3049 of 3049), doc 0, fuzz 0, bins_gates 0, archive_corpus 0,
archive_validator_corpus 0, pack 0, invoice 0, invoice_report 0, invoice_verapdf 0, artifacts 0,
art_verapdf 0. nextest's failures equal `expected-failures-current.json`'s: none. Conformance was
100, failing 1 of 540 on this paragraph, then unwritten. Rerun on the finished record: conformance 0.

**Ledger:** no row moved. No owner audit file edited. **Left, in order.** (1) The `PerDocument`
rows' losses on the page. (2) Q2332's answers. (3) A structure destination standing alone.
