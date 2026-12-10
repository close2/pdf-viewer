# 2683 — A signed field's lock reaches the verdict, and the PDF/A walk says what the code does

2026-12-10, `pdf-viewer-lane5` on branch `round-2683` (244af5031, `main`). The PDF/A validator lane.

- **2387-Y30, premise held**: `field_lock_permissions` had one caller, `pdf_model::restriction`, and
  an approval signature whose field's `/Lock` states Table 236's `/P 1`, followed by an update
  drawing on a page, was called *locally valid*. `signature::field_lock_of` reads the level one
  signature's own field states, from the revision it signed (ADR 4058's rule), `None` where a
  stricter MDP level is in effect ("the new number is ignored"); `Compared` ranks the changes after
  it and `binding::Transform::FieldLock` names it where it withholds the word (ADR 5669). The
  ranking is Table 257's with its DSS/timestamp carve-out: errata issue #131, *ISO approved*, adds
  that carve-out to Table 236's `/P` (ADR 3581). Tests:
  `signature_binding::a_change_a_signed_fields_lock_does_not_permit_withholds_the_word` (failed on
  the unfixed tree at "signature is locally valid"; its control, a `/Lock` with no `/P`, keeps the
  word) and `signature::a_fields_lock_level_binds_its_own_signature_unless_a_stricter_one_is_in_effect`.
- **The PDF/A walk**, read against today's code: W16 and W18 stale (five shapes already taught; the
  settling line quoted word for word). W17, W19, W20, W28, W29, W30, W31 rewritten in text and
  diagrams: the settle's three triggers; `decide`'s inputs and order; `decided_by_the_file` →
  `appended_pages` → `configured` → `decide` with raised judgements and the four `met_by_*` passes;
  the packet composed in stage 2; the copy's four conditions; the third `discard` site; the
  `Contribution` fields, `resolve_the_external_data`, and `Exit`'s seven statuses (a tool request
  past `MOST_TOOL_PASSES` is exit 6, `CouldNotRun`, not `Usage` as W31 said). **W52**: the
  signature walk names `NoDigestOfTheDocument` and `Verdict::reached`'s mapping, and
  `Reservation::ChangeNotDecided`'s doc comment lists every variant it takes; the walk's
  binding sentence names Table 236.
- **2308-T05**: `tests/support/mod.rs::file_structure_faults` asserts §7.5 (startxref and `/Prev`
  read whole, every offset on its `N G obj`, nothing at or past `/Size`, no repair) with this
  tree's reader; the twelve qpdf pass/fail sites call `assert_file_structure`, which prints qpdf's
  verdict beside it; four tests renamed `…_holds_the_file_structure`, and a test shows the check
  fails on a shifted offset (ADR 5670).
- **Ledger**: §12.7.5.5 `implemented`, two tests and a sentence added; §6.2's test renamed.

**Gates.** `final.sh` over `-p pdf-signature -p viewer-core -p pdf-transform`: fmt, clippy
`-D warnings`, pdf-sandbox and pdf-transform bins, nextest, rustdoc, fuzz check (a public variant
and function added), conformance: fmt 0, clippy 0, bins 0, nextest 0 (3175 passed, 38 skipped;
`audit-diff.py` failed 0, expected 0), rustdoc 0, fuzz 0, conformance 0, stamp equal at both ends
(a first run's clippy 101, `assert_is_empty` in a new test, fixed and run again). Archive corpora
not run: no `pdf-archive` code or `archive` module changed.

**Left, in order.** (1) The validator's open queue findings. (2) Walk gates 2321-W57, W58, W59.
