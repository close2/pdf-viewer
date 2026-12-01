# 2429 — The teaching walks teach the code as it is, and end at a command

A docs round on main at `22c0042e5`, in the worktree `pdf-viewer-lane5`. It took the fifteen findings
review 2398 left on `doc/teaching/` (T07, T08, T09, T14, T20 to T30), each read against the code at
HEAD first. ADR 4151 records the one decision; ADRs 4152 to 4154 and Q1528 are unused.

- **Text walk.** T20: §9.10.2's methods "by their priority", the clause's glyph-name-then-collection
  order stated and why the code's reverse never competes (`opening.rs` gives a font one or the
  other). T22: the gap step comes before characters and boxes, as `show_text` calls it. T09: the
  structure-element route of `accessibility` and `enclosing`, and its deferral. T23: `/OC`, `/AF`.
  T21: a form or image `XObject` with its own `/StructParent` beside the annotation. T24: `Query::Text`.
- **Glyph walk.** T08: the unhinted redraw is recorded and said by `report_unhinted_glyphs`. T25:
  `owed_font_report` at the start of `show_text`. Both in stage 3's diagram.
- **PDF/A walk.** T07: the three `Err(Refusal::Reconstructed)` routes, in prose and both diagrams.
- **Form walk.** T26: Tab is no field's key; it reaches `keys::meaning`, and `move_focus` commits.
  T27: `held_to_max_len` and the `/CO` walk after every applied edit.
- **Signature walk.** T29: the commit pin is gone. T30: Ed448 private to `pdf-signature`,
  brainpoolP512r1 in `pdf-pki`, shared with key agreement.
- **T28.** The `quorra` window comment cited `keys_reach_the_field`, which never existed; it names
  `window/headless.rs`'s `a_typed_path_is_read_once_at_enter`, which types `o` and `/` into a field.
- **T14 (ADR 4151).** Four fixtures under `doc/teaching/fixtures/` and a `## Run it` at the end of
  every walk; every command was run. Running the PDF/A one found the listing's `0.8 0 0 0.2 rg`
  (four operands): it is `0.8 0.2 0.2 rg`, and the counts are the run's (141, 149, sixteen);
  veraPDF finds the output compliant. The glyph and text readbacks match the walks unchanged.

Left for code rounds: `codes.rs`'s comment still says the collection is in "the clause's own
position" (T20's code half; `pdf-font` is not this round's); no test presses Escape or `?` at a
`quorra` field; the window comment above the citation still tells its history.

Ledger: no row moved; this round changed no clause's code.

**Gates.** fmt 0 and clippy `-D warnings --all-targets` 0 over `-p viewer-ui`; `pdf-sandbox --bins`
0; nextest `--lib --bins --tests` of `viewer-ui` under `xvfb-run -a` 0, 167 passed, against an empty
`expected-failures-current.json`; rustdoc `-D warnings --document-private-items` 0. `fuzz` is not
owed: no public type changed. Every `Run it` command exited as its walk says, and `quorra` under
Xvfb printed the signature walk's four `note:` lines unchanged. `cargo test -p conformance
--no-fail-fast` 0, the `teaching` test included.
