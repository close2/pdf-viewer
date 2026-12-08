# 2618 — No test reads another run's scratch, and an unembedded `/DA` font at the face's widths keeps the claim

2026-12-08, `pdf-viewer-lane6` on main 1c0a04c9b.

- **The flake (record 2614's trap)**: `pdf-transform --test verbs`'s `scratch()` made
  `pdf-transform-test-<pid>-<n>` with `create_dir_all`, and nextest runs every test as a process, so
  a recycled pid entered a dead run's directory. Reproduced by pre-creating, from one Python process
  (a shell loop's own `mkdir`s use up the pids it means to predict), the next 199 pids' `-0`
  directories with a `stale.pdf`: `a_single_valued_flag_given_twice_is_a_usage_error` failed with
  `nothing written: {"stale.pdf"}`; after the fix it passes and leaves the 199 untouched.
- **The fix**: `tools/conformance/test-support/scratch_dir.rs`'s `ScratchDir` makes its directory
  with `create_dir`, passes over a name that exists (never entering or removing it), and removes its
  own on drop. Swept into every pid-named scratch directory of `pdf-transform`'s tests (verbs,
  panics, confined, gate, writer, merge, pages, split, optimize, linearize, archive's remedy guard
  and its `or_else_to`, `recovered`, `configured_press`, `derived_converted`) and `quorra-draw`'s.
  Left by name: the viewer hosts' tests (`viewer-qt`, `viewer-gtk`, `viewer-confined`, other lanes'
  files this round), `print-windows`, `pdf-signature`'s on-disk test, and `quorra-transform`'s own
  `files.rs` unit tests, which remove their pid-named directory first. 4 330 of this user's 4 362
  `/tmp/pdf-transform-test-*` leftovers removed; the 32 touched in the last hour were left.
- **Left 1 of 2614 (ADR 5149)**: `pdf_font::shipped_program::for_an_unembedded_font` takes a simple
  font outside the fourteen stated by name alone and a font described without a program, where the
  viewer draws it from the shipped face unfitted at the face's own widths (within 1/1000 em), and
  holds the written font to the drawing by reading it back. Widths that are not the face's stay the
  named removal: **Q2116** asks the owner.
- **veraPDF 1.30.3 UA-1** on `PDFUA-Ref-2-10_Form` filled, as shipped and with its `/DR` font
  restated as `/Arial` alone and as a described TrueType Arial (`r2618/vera/`): all three compliant,
  106 rules, none failed.

**Habit.** To predict the next pids, spend none: one process creates the directories.

**Left, in order.** (1) Q2116. (2) The sweep's remainder above, each in its own crate's round.
(3) Record 2598's left 2 and 3.

**Gates.** Over pdf-font, pdf-model, pdf-transform and quorra-draw: fmt 0, clippy `-D warnings
--all-targets` 0; the bins 0; nextest `--lib --bins --tests -j 8` under `xvfb-run -a` with pdf-archive
and viewer-core 6 787 of 6 789, the 2 a label holding `/` (fixed: one path component), then pdf-font,
the archive, verbs, panics, confined, writer, quorra-draw and the fill tests 1 471 of 1 471; the
manifest expects none; rustdoc private 0; fuzz check 0 (a public type renamed); conformance 0 after
`git add -N`.
