# 2506 — Every field value is checked on the printed page, and a blank stored appearance is repaired

2026-12-03, worked in the worktree `pdf-viewer-lane6` on main at `108f30bb9`. RFC 0017's phase 1,
first round. The owner: "be extra careful that what we print is correct."

- **Fixtures first** (`crates/viewer-core/tests/print_field_values.rs`, 18 tests through `Viewer`
  and `Query::PrintPage`). They cover ADR 4340 check 2's list and pdfium issue 932's shape, and each
  comment names its clause. With the repair switched off, the empty-`/Tx` fixture printed
  `printed: "", verdict: Missing`, which is the owner's defect on main.
- **Measured**: `pdf_render::Command` carries neither a glyph's Unicode nor an annotation. The text
  layer carries Unicode. Provenance existed only for tagged documents. ADR 4341 records a span per
  drawn annotation over the text layer (`Interpretation::annotations`), with the codes that painted
  nothing (modes 3 and 7, size zero, no outline) and the clip. The display list is unchanged, so
  no launch or turn walk was owed.
- **Check 1** is `pdf_model::printed::check`. `Query::PrintPage` runs it on every page and returns
  `PrintPage::fields`. Every loss is also a sentence naming the field, its object and its page.
- **Repair** (ADR 4342, ADR 4338 point 3): `appearance::repairs`. A cyclic field is excluded, and a
  repair is named only where a value was laid out (`Regenerated::laid_out`).
- **Loss sentences** (ADR 4343): `Unsupported::Annotation` carries the object, and print reports
  begin "page *p*: ".
- **Two tests changed**, neither an audit test. `choosing_an_item_replaces_the_stored_list…` now
  states no `/V`, since its `/V` over a blank `/Tx` is the repair's case. The first full run found
  `issue12963.pdf`'s cyclic widgets repaired, which led to the cyclic guard.
- **Ledger**: §12.5.3, §12.5.5, §12.7.3 and §12.7.4.3 stay `implemented`, each with a print-intent
  sentence and the fixtures as tests.

- **The launch regate failed** on `opt_demo.pdf`'s first frame, at 3305.1 thousand instructions against
  3183.0. The repair test read whole fields; ADR 4341 point 5 and ADR 4342 point 2 brought it to
  3184.4, and ADR 4344 (`NeedAppearances` read once per document) to 3141.1. No band moved.

Left, in order: buttons' state in check 1; carrying `fields` across `viewer-confined`; ADR 4337's
silent-job refusal; check 1 inside the `print-job` crate; checks 3 and 4.

**Gates.** `cargo fmt --check` exit 0 and clippy `-D warnings --all-targets` exit 0 (`pdf-model`, `viewer-core`).
The workers build exited 0. Nextest of `pdf-model` and its 27 reverse dependents ran 7892 tests: 7890 passed
and 2 failed, the two tests above. After the fixes, nextest of `pdf-model`, `viewer-core`,
`pdf-transform`, `pdf-archive` and `viewer-host` passed 6543 of 6543 (exit 0). Neither run differed from
`expected-failures-current.json`. Rustdoc `-D warnings` exit 0, `fuzz` `cargo check --bins` exit 0, and
`cargo test -p conformance` passed with this paragraph written.
