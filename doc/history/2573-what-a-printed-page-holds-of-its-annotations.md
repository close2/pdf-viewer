# 2573 — What a printed page holds of its annotations

2026-12-06, worked in the worktree `pdf-viewer-lane6`, on branch `round-2573` at `4e21ed214`.
The owner on printing ("omitted text of input fields ... should never happen"); ADRs 4337, 4340.

- viewer-gtk's two `shown_here` clip-window tests (records 2565, 2567, 2569): no feature decides
  them. `Opening::start` asks whether `quorra-sound` lies beside the test binary; a workspace build
  builds it and a `-p` set does not, so the window played nothing itself and Table 294's `/W` 0 and
  1 renditions were not viable. Reproduced with only `pdf-media-worker` built. The harness now
  states `Hearing::HereWithPicturesInWindows` through a private `Opening::start_hearing` (ADR 4789);
  all seven `shown_here` tests pass with the helper unbuilt.
- Review `doc/reviews/2573-what-a-printed-page-holds-of-its-annotations.md`: every Table 171
  subtype with and without `/AP`, §12.5.3's flags, §12.5.5's selection, every field kind, redaction.
  New `pdf-model` `printed_annotations` (in `annotations_suite`) holds each subtype's outcome on
  paper: drawn, named, or nothing with the clause that owes nothing.
- Finding, fixed (ADR 4790): a window that delegates its fields to controls (`quorra-gtk`,
  `quorra-qt`) printed every delegable field blank — the delegation stayed in force under
  `Purpose::Print`. `pdf_model::content` now delegates under `Purpose::View` only. Test
  `a_window_drawing_its_fields_in_controls_prints_their_values` failed first (`Missing`).
- Finding, fixed (ADR 4791): `annotation::displayed` read only the clearing half of a hide action,
  so the print check asked a hidden widget for its value and named a false loss.
  `a_widget_a_hide_action_hid_is_not_asked_for_its_value_on_paper` failed first (1, not 0).
- A premise that did not hold: a combo box of export/name pairs was expected to print the name for
  an export `/V`; §12.7.5.4 makes `/V` the name, so the test states that and passes.
- Left, in order: the GTK, Qt and C ABI dialog routes say losses after spooling and never ask (ADR
  4337 point 5); print tests for added annotations, signature widgets and field ReadOnly/Locked.

**Gates.** Over pdf-model, viewer-core, print-job, viewer-host, viewer-gtk, viewer-qt, viewer-ffi,
viewer-confined and viewer-ui: fmt 0, clippy `-D warnings --all-targets` 0, workers built 0;
nextest `--lib --bins --tests -j 8` under `xvfb-run` 5378 run, 5378 passed (both `shown_here`
clip-window tests among them, and alone with `quorra-sound` unbuilt: 7 of 7); the difference from
`expected-failures-current.json` (empty) is none. The gnu lint 0; rustdoc `-D warnings` private of
pdf-model and viewer-gtk 0; conformance 0. Fuzz not owed: no public type changed.
