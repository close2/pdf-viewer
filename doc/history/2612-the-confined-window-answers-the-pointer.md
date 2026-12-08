# 2612 — The confined window answers the pointer

2026-12-08, `pdf-viewer-lane5` on main `bb83d0d62`.

- **The pointer (ADR 5101)**: `quorra-gtk --confined` sends a move, a press, a drag and a release
  as `Command::Pointer` in device pixels, so the worker's viewer selects by drag and follows
  §12.6.4's actions on a click. The pointer's last point travels with each `Batch`; the courier asks
  `LinkAt`, `TextAt` and `FieldAt` about it after the commands, and `Heard` answers them for that
  point only. A held move or drag step behind one of its kind is replaced. `viewer_host::Under::at`
  takes `&dyn Answering`, and `form::field_at` (the first of `clicked`'s questions) is new, so the
  cursor and a field's name are one decision either side of the pipe; a click on a field names it
  as not yet filled here.
- **A link's URI (ADR 5102)**: `Event::OpenUri` is carried out at `--links`' level through
  `viewer_host::link`, the in-process window's sentence and question; `Confining` gained `links`,
  and the GTK question dialogue is `host::question_window`, which `Host::put_a_question` now calls.
- **Tests**, through the window under `xvfb-run` against a `viewer_core::Viewer` given the same
  viewport, levels, open and pointer commands: `a_link_clicked_through_the_worker_is_followed_as_in_process`
  (cursor, URI said at *refuse*, a destination turns both to page two),
  `a_drag_selects_the_same_text_through_the_worker` (same text and shapes, drawn),
  `a_click_on_a_field_names_the_same_field_through_the_worker`; and `Heard`'s
  `positional_answers_are_for_the_point_asked_only`. Planted: `LinkAt` answered false and drag steps
  not sent failed the first two; `FieldAt` unanswered failed the third.
- **The password and the fragment (ADR 5103)**: `Event::PasswordRequired` puts the GTK window's own
  prompt (now `host::password_window`, which `Host::ask_for_a_password` calls), counted by
  `password::Asking`; the password crosses inside `Command::Open` to the same worker and is kept
  for a restart; `Confining::fragment` reaches the first open. Tests: a wrong then a right
  password, read back decrypted; a closed prompt said; `page=2`. Planted (password and fragment
  dropped) the first and third failed.

**Gates.** Over `viewer-confined viewer-host viewer-gtk viewer-qt viewer-ffi viewer-ui`: fmt 0,
clippy `-D warnings --all-targets` 0; the gnu lint 0; `pdf-sandbox`, the six crates' and the media and
transform workers' bins 0; nextest `-j 8` under `xvfb-run -a` 1 219 of 1 219 (twice more over
`viewer-gtk`, 90 of 90); `cargo test -p viewer-gtk --lib` 77 of 77; rustdoc private of viewer-host
and viewer-gtk 0; conformance 0. Trap: one display serves every test process of an `xvfb-run -a`
nextest, so other tests' windows send a confined window real crossings that move its pointer; the
first whole run hung `hover` once, and it now says its point again (its comment).

**Left, in order.** (1) `doc/todo/15`'s rows: a second document (tabs); then fields filled (`Query::Fields`), annotations and popups; then the panels,
accessibility, printing and `Event::NeedsFile`'s links. (2) `--confined` as the default, then
`viewer-qt`.
