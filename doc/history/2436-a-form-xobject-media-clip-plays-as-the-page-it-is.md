# 2436 — A form XObject media clip plays as the page it is

A clause round on main at `4c0f1452a`, in the worktree `pdf-viewer-lane4`. It built
`doc/questions/A1240` (Q1240 option 1), owed since 2026-11-29 and unbuilt at HEAD: the clip was
judged viable and then refused with "only this processor could play". ADR 4179 records it and
supersedes ADR 1960 §2's second bullet (a pointer line in 1960); ADRs 4180 to 4182 and Q1556 are
unused.

- **Judged for this processor, for every host.** `Data::Form` carries the stream; `Walk::played_here`
  takes a form clip (or a section chain ending in one) whatever `Players` says. Table 291's `/D`,
  `/RC`, `/F`, `/A` and `/V` are honoured; `/F` 3 and `/C` true are non-viable in `MH`, set aside in
  `BE`; Table 294's `/W` 0 and 1 likewise, `BE`'s set aside for the rectangle; `/W` 2 draws nothing.
- **Drawn by the page renderer.** `ViewState::set_form_in` holds a `FormInRect`; the interpreter
  paints `/B` at `/O` and runs the form as an appearance, placed by `form_placement` and clipped to
  `/Rect`. On the screen only.
- **Clocked by the viewer.** `Open::form_clocks` counts ticks from `Playing::active_seconds`;
  `Query::TimerDue` answers the time left; Table 218's `/OP` 1, 2, 3 and 4 act on it in the viewer.
- The exclusion text is gone from `media.rs`'s module comment, `Clip::describe` and
  `interact::rendered`.

Red first: with the refusal put back, `viewer-core/tests/form_clip.rs` failed both tests (the
refusal note, and `/OP` 1 reaching the host as `OperateMedia`).

Ledger: no status moved (13.2.4.2 and 13.2.5 `implemented`); 13.2.4.2's excluded-list sentence is
replaced and both rows name the new tests.

**Gates.** Over `-p pdf-model -p viewer-core -p viewer-host -p viewer-gtk -p viewer-qt` (the
touched crates and the reverse dependents that read `media::judge`): fmt 0 and clippy `-D warnings
--all-targets` 0 (101 three times before, on `doc_markdown`, `too_many_lines` and a test's
`panic`); `pdf-sandbox --bins` 0; nextest `--lib --bins --tests` under `xvfb-run -a` 0, 4675 run
and passed, none against an empty `expected-failures-current.json`; rustdoc `-D warnings
--document-private-items` 0 for `pdf-model` and `viewer-core`; `fuzz` `cargo check --bins` 0;
`cargo test -p conformance` 101 on this record's unfinished gates paragraph, then 0. The counted
launch (`tools/state.sh --round 2436 launch`) 0: 37 figures banded, none outside.

Left: `/F` 3's scrolling interface for a form clip (a scroll offset and the hosts' wheel); a
controller over a form clip; a form clip's `/OP` 0 does not stop a sound the window plays in the
same annotation.
