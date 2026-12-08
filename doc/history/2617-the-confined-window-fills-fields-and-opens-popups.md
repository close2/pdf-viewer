# 2617 — The confined window fills fields and opens popups

2026-12-08, `pdf-viewer-lane5` on main `97b9f2985`.

- **Fields (ADR 5141)**: the courier asks `Fields` every exchange and `Heard` answers it;
  `viewer_host::form::fields(&dyn Answering)` reads it for both GTK windows. The in-process
  window's placement is now shared in `controls` (`stale`, `build_all`, `place`, `write_back`),
  so `quorra-gtk --confined` puts the same `GtkEntry`, check button and drop-down over each widget
  and sends the same `Edit::SetField`, `CommitField`, `CancelField`, `OpeningList`/`OpenedList`
  (on `Event::ListOpens`) and `Command::Keys` (`host::keys_held`) through `viewer_host::TypedPaths`.
  The controls are overlay children placed by `get-child-position`, because a `GtkFixed` over the
  page area would take every press from the area's gestures. The first `Event::Dirty` says once
  that a fill is not saved from this window. A click on a field is no longer named as unfilled.
- **Popups (ADR 5142)**: the courier asks `Popups`; `viewer_host::popup::open` reads it for both
  windows, and the in-process window's popup widget (`host::popup_widget`) goes in an untargetable
  layer under the chrome. A click on a note reaches the worker as `Command::Pointer`, which toggles it.
- **Tests**, the confined window beside a `viewer_core::Viewer` given the same commands, compared
  through `viewer-host`: `a_value_typed_through_the_worker_is_the_field_s_value_as_in_process`
  (same fields, the entry shows "Grace", page one's pixels change, the unsaved sentence);
  `a_box_ticked_and_an_option_chosen_through_the_worker_are_as_in_process`;
  `a_note_s_popup_opens_and_closes_through_the_worker_as_in_process`; 2612's field test now reads
  the placed entry. Planted: `Fields` unasked failed the first two and 2612's; `Popups` unasked
  failed the third; `SetField` not sent failed the first two.

**Gates.** Over `viewer-confined viewer-host viewer-gtk viewer-qt viewer-ffi viewer-ui`: fmt 0,
clippy `-D warnings --all-targets` 0 (after a test-only fix); gnu lint 0; `pdf-sandbox`,
`pdf-media-worker`, `pdf-transform` and the six crates' bins 0; nextest `-j 8` under `xvfb-run -a`
1 222 of 1 222, failures equal to `expected-failures-current.json` (none); `cargo test -p viewer-gtk
--lib` 80 of 80; the confined suite again after the fix, 18 of 18; rustdoc private of viewer-host
and viewer-gtk 0 (the first run died on an sccache server reset, rerun clean); conformance 0.

**Trap.** A text annotation's icon keeps its size as the page is magnified (§12.5.6.4 makes it
behave as `NoZoom`), so a test clicking its `/Rect`'s middle at 2.67 device pixels per point
missed it: click near the `/Rect`'s top-left corner.

**Left, in order.** (1) `doc/todo/15` row 2's rest: a press on a control told to the worker as
well (`pointer_through_a_control`, a widget's `/AA` `D`/`U`), and a note's text edited in its
window (`Edit::SetNoteText`). (2) A second document (tabs). (3) The panels, accessibility,
printing, `Event::NeedsFile`. (4) Saving, after round 2615. Then `--confined` as the default.
