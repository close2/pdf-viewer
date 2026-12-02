# 2450 — A fresh copy keeps a stream's own crypt filter and states no broken signature

A writer round on main at `2878446fe` (`pdf-viewer-lane3`). It closes the two edges record 2446 left
in `pdf_syntax::write::fresh_copy`. Each step's test was red at HEAD. ADRs 4235 and 4236.

- **A stream's own crypt filter crosses (ADR 4235).** `Assembly::carry_crypt_filters_of` records
  that the output's encryption dictionary is the source's own, so a stream copied out of that
  source keeps its §7.4.10 `/Crypt` stage, which `carried_stream_dictionary` would otherwise take
  off. The writer's `Protected::method` already encrypts under the filter the stage names, or
  leaves `Identity` in the clear. Test:
  `encryption_fixtures::a_fresh_copy_keeps_each_streams_own_crypt_filter`. The fixture is a
  self-made revision 4 file with `StdCF` (`AESV2`) as default, one stream under its own `Secret`
  (`V2`), and one under `Identity`. At HEAD it failed at "the stage is kept": the copy read back,
  but under the default filter.
- **A signed source's copy states no signature (ADR 4236).** §12.8.1 leaves the full save's
  answer open, and Table 225 foresees the confirmation the windows already ask for, so this is a
  choice. It is the one every whole-file verb makes. `Unsigning`, the field walk (`form_fields`,
  formerly `merge::fields_of`) and the edits (`Unsigning::unsigned_objects`, formerly
  `optimize::unsigned_objects`) moved down to `pdf_syntax::serialize::unsigning`, beside the
  closure walk. They read through an edit log, and `merge`, `split`, `optimize`, `redact` and
  `fresh_copy` all call them. `FreshCopy::signed` became `FreshCopy::unsigning`, and
  `Written::signed_copy` became `Written::unsigned_copy`. The core reports one note per unsigned
  field, one for `/Perms`, and one where a signature could not be removed. Tests:
  `pdf-syntax/tests/fresh_copy.rs` (at HEAD it failed at "no /Perms names a signature") and
  viewer-core's `editing::tests`.
- A warning's sentence for a direct signed field had lost its line continuations and carried runs
  of spaces. It is whole again in `signatures::warnings`.

Ledger: no status moved. §7.4.10, §7.6.6 and §12.8.1 stay `implemented`, each with the new test
named.

**Gates.** These ran over pdf-syntax, pdf-model, pdf-transform and viewer-core. fmt gave 0 and clippy
`-D warnings --all-targets` gave 0. The `--bins` build gave 0. Nextest ran 6113 tests and all 6113
passed, against an empty `expected-failures-current.json`. Rustdoc gave 0 and fuzz gave 0. Conformance
gave 0 apart from `records`, which read this record before its gates were written, and passed once
they were. The counted launch (`--round 2450 launch`) gave 0, with 37 figures banded and 0 outside.
