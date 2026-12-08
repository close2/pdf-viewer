# 2602 — No witness fails on load, and the confined GTK window draws its marks on the device

2026-12-07, `pdf-viewer-lane5` on rounds 2591 to 2596, 2598, 2599 and 2600 (unmerged).

- **The B01 witnesses (ADR 5021)**: nine bounded at one or two seconds of processor time claim a
  count, not a speed — `pdf-model`'s three on the chain (`hostile_forms.rs`), `viewer-core`'s
  read-back, `viewer-host`'s and `viewer-ffi`'s two (64 MiB counted) and `viewer-confined`'s three
  (each message's bytes). Their bound is now a thirty-second hang guard. Plants: a `QualifiedName`
  whose clone writes its text failed all six memory witnesses at "memory allocation of 67108864
  bytes failed"; a wire that writes each name's text before its links failed the three wire
  witnesses on the count (136 388 281 bytes). `viewer-qt`'s sibling is the orchestrator's, left.
- **A witness that ate the machine**: on that wire plant, `a_deep_chains_print_verdicts_…` built the
  whole chain first and reached 37 GB before it was killed — no memory bound reaches the crate. It
  now encodes the 64-level chain first, as its siblings do, and fails in 0.33 s.
- **Where time is the claim (ADR 5022)**: B02, B06, B09, D03, D08, D09, the nesting cut and
  `hostile_walks` keep their bounds; eight copies of each on one processor (`taskset -c 30`) all
  passed, 40 of 40 for the walks.
- **The confined window on the device (ADR 5023, superseding 5007)**: `PageLane`, `Handed` and
  `ReadBack` take `R: DrawRequest = RenderRequest`; `DrawRequest::ink` is required, and the confined
  window counts its own (a list that crossed again as the same `Arc` keeps its number).
  `ConfinedWindow` offers marks to the lane before the drawing thread, gives it what the lane hands
  back, prices processor draws to it and titles as the in-process window; `quorra-gtk --confined`
  brings the device up before GTK. Test `page_one_s_marks_are_drawn_on_the_graphics_device` passed on
  llvmpipe and on the RX 580 (lock held 189 ms); with the offer planted out it failed on its claim.

**Gates.** Over `viewer-host viewer-device viewer-gtk viewer-ui viewer-qt viewer-ffi viewer-core
viewer-confined pdf-model`: fmt 0, clippy `-D warnings --all-targets` 0; the gnu lint 0; the four
crates' bins 0; nextest `-j 8` under `xvfb-run -a` of the eight viewer crates 2 094 of 2 094, of
`pdf-model`'s `forms_suite` 440 of 440; `cargo test -p viewer-gtk --lib` 67 of 67; rustdoc private 0;
conformance 0 after this paragraph; `state.sh launch` 49 banded, 0 outside.

**Left, in order.** (1) Wall-clock assertions outside the harness (`grep -rn "elapsed() <"
crates`): `viewer-gtk`'s 250 ms Escape bounds, `viewer-device`'s 510 ms, `pdf-script`'s 2 s,
`pdf-model`'s `page_tree_nodes` 1 s. (2) D09's margin (about five) if it fails on load: a count of
walks. (3) `doc/todo/15`'s viewer behind a pipe.
