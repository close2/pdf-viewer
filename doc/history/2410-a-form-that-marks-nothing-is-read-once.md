# 2410 — A form that marks nothing is read once, and no cutoff stands in for knowing

Round 2410, in the worktree `pdf-viewer-lane5`, on main at `5a367dbcf`. It built the owner's amended
`doc/questions/A1135` and review 2391's Y01, replacing ADR 3929's operator cutoff. Each step's test
was seen to fail on main first. ADRs 4075 to 4078; Q1452 unused.

- **The memo** (ADR 4075): `content/markless.rs` decides once per form, from its bytes and bottom-up
  over the forms it reaches, whether its content can leave anything; §8.10.1's save and restore is
  the argument. `draw_shown_xobject` reads such a form's dictionary as always and skips its content.
  Tests: `a_fan_out_of_forms_that_mark_nothing_is_decided_once_per_form` (main: reported
  `MAX_BARREN_OPERATIONS` after 4.9 s), `a_fan_out_of_forms_that_only_set_state_is_decided_once_per_form`
  (main: `ListBytes` past 2 GiB after over 60 s),
  `a_fan_out_whose_leaf_is_long_and_marks_nothing_lexes_its_leaf_once` (Y01; main: killed at 70 s).
- **The culling** (ADR 4076): where the `/BBox` clip's chain admits nothing, a form that leaves only
  marks is not entered. Tests: `a_fan_out_that_paints_behind_a_disjoint_clip_is_not_entered` (main:
  killed at 70 s), and two controls that pass on main and here — a box touching the clip is entered,
  text behind a disjoint clip is still read.
- **The cutoff** (ADR 4077, superseding 3929): `barren.rs`, `Interpretation::barren_operators`,
  `list_budget::Kept` and `examples/barren_work_census` are gone. What is left is the person's:
  `viewer-confined`'s `a_page_whose_forms_keep_nothing_and_never_finish_is_cancelled` opens forty
  levels of `/F Do /F Do` over `f` and cancels it.
- **Y01**: no bound counts operators, so none counts the wrong quantity; a form is lexed once.

**Pixels.** `tools/state.sh golden`: held 877, moved 97, each "list only", no raster moved — the
cull's `clip_extent` fills `Path::hull`'s cache, which the list's `Debug` prints; regenerated.

**Launch.** First counted: exit 101, `frame_kinstructions` 10953.8 on `PDF20_AN001-BPC.pdf` (to
10949) and 3184.5 on `opt_demo.pdf` (to 3183). Callgrind of page one, one rayon thread, HEAD
against the tree (ADR 4078): not the scan, not `clip_extent` (390), but `next_step` with a second
caller and no longer inlined into the token loop, +63.6 and +4.4 thousand. Each caller now has its
own copy (`next_step::<SCAN>`). Counted again: exit 0, 37 banded, 0 outside; first frames against
round 2409's on `52d4b118a` +0.5, +0.1, +1.4, +2.1, +0.1 and -0.6 thousand.

**Gates.** Over `-p pdf-model -p viewer-confined -p conformance`, nextest also over their reverse
dependents, after ADR 4078: fmt, clippy `-D warnings --all-targets`, `cargo build -p pdf-sandbox
--bins`, rustdoc and `cargo test -p conformance` exit 0; nextest `--lib --bins --tests` (eleven
reverse dependents too) 5510 passed, 60 skipped, no difference from `expected-failures-current.json`.

Left: ADR 4077's time-only fan-outs. A ten-minute `page` fuzz run met two (60 s timeouts): the
forty-level fan-out with one form's `/BBox` or object header damaged, a report at every reading.
