# 2432 — A supplied template recalculates, and five comments say what is

A leftovers round on main at `e26bb8d41`, in the worktree `pdf-viewer-lane5`. Six items from the
reports of rounds 2420, 2422, 2424 and 2429, each read at HEAD first; all six were real. No ADR was
needed (ADRs 4163 to 4166 and Q1540 are unused): each change applies a decision an ADR already holds.

- **Table 224's `/CO` after a supplied template (2420).** `ViewState::supply_named_pages` imported a
  template's fields from the file a host supplied and did not walk the calculation order, where
  `import_fields` does. `forms_data`'s new
  `a_template_in_another_file_recalculates_once_its_fields_arrive` failed first (`copy` stayed `0`
  after `name` became `7`), and passes now: the supply recalculates when a template's fields matched
  a widget. An `/APRef` alone changes an appearance and no value, so it does not.
- **§9.10.2 in `pdf-font`'s `codes.rs` (2429).** The comment said the collection is read "in the
  clause's own position"; the clause prints the glyph name second and the collection third. It now
  says the code reads the collection first and why that decides nothing (`load_simple` and
  `load_composite` give a font one or the other); the doc comment names all three methods.
- **`?` and Escape at a `quorra` field (2429).** `window/headless.rs`'s
  `question_mark_and_escape_go_to_the_field_being_typed_into`: `?` is typed into the value and the
  notices card stays down; Escape gives the keyboard back and the field shows its value from before
  the typing (ADR 2756). It passed first time: no defect.
- **Two comments that told their history (2429, 2424).** `quorra/window.rs`'s field-keys comment
  says what the order is (ADR 0201, ADR 2756) and names both tests that hold it;
  `quorra-transform.rs`'s ask-level comment says a terminal asks and a pipe does not (ADR 0875 §2).
- **`viewer-confined`'s `From<TransportError>` (2422).** The match cannot be wildcard-free:
  `TransportError` is `#[non_exhaustive]` in another crate. The comment now says so, and that a new
  variant arrives as `WorkerDied`, which `Resuming::after` — the wildcard-free match — answers.
  The crate-level claim about `Resuming::after` was already true.
- **`launch_path.rs`'s `the_performance_cores`.** Says what it does on any machine and where the
  two classes of core were found, without calling that machine "here" (ADRs 0884, 0894).

Ledger: no row moved; §12.7.8.3.3 stays `departed` and §9.10.2 `implemented`.

**Gates.** Over one fixed `-p` set — `pdf-model` and its reverse dependents but `render-gpu` (its
hardware suite still owes a scripted run, and it never calls the supply), and `pdf-font`: fmt 0,
clippy `-D warnings --all-targets` 0, `pdf-sandbox --bins` 0, nextest `--lib --bins --tests` under
`xvfb-run -a` 0 (8242 passed, 78 skipped) against an empty `expected-failures-current.json`. rustdoc
`-D warnings --document-private-items` of the five touched crates 0. `tools/state.sh --round 2432
launch` 0: 37 figures banded, 0 outside. `fuzz` not owed: no public type changed. `cargo test -p
conformance --no-fail-fast` 0.
