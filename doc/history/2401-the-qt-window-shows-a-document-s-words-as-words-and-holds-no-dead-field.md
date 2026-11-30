# 2401 — The Qt window shows a document's words as words and holds no dead field

Round 2401, in the worktree `pdf-viewer-lane4`, on main at `bc99fdf4e`. It fixed review 2392's Q01,
Q02, Q03, Q05 and Q11. Each finding has a test that was seen to fail before the fix and passes
after it. ADRs 4043 to 4046.

- **The harness.** `window_checks` (`cpp/host.h`, declared in the bridge and called only by
  `src/host/tests/window_checks.rs`) builds the real `MainWindow` on Qt's offscreen platform and
  checks it from inside. `cxx` refuses `#[cfg(test)]` on a bridge item, so `mod bridge` expects
  `dead_code` outside the tests.
- **Q01** (ADR 4043): the file-select chooser is `chooseFileInto(QPointer<QLineEdit>)`. Before the
  fix, the check (the field's `deleteLater` run inside the dialogue's loop, then the dialogue
  answered) died of `SIGSEGV`.
- **Q02** (ADR 4044): `plainLabel` makes every label and `plainTip` sets every tooltip, except the
  escaped rich reply thread. A census test holds that rule; main had 11 labels and 4 tooltips
  outside it. `Host::say`'s `note:`, the field and click notes, and `Host::title` go through
  `viewer_host::untrusted::said`.
- **Q03** (ADR 4045): `print_page` says each report through `Host::say` and keeps the unprinted
  pages. `print_finish` ends a drawn job with "the print job was sent, but page N …". The window's
  own `say` goes through `say_for_the_window`. `print_reports` is gone from the bridge.
- **Q05, Q11** (ADR 4046): the page ignores every button but the left one. The toolbar's actions
  carry words as tooltips and accessible names.

Left: Q04, Q06 to Q10 and Q12 of review 2392, in its order. `viewer-gtk`'s toolbar names (Q11's
GTK half). The chooser check does not drive a real `/Dur` turn; it plants the rebuild's
`deleteLater` directly.

**Gates.** Over `-p viewer-qt -p viewer-host -p viewer-core -p conformance`: fmt exit 0; clippy
`-D warnings --all-targets` exit 0 (after the `dead_code` expectation); `cargo build -p
pdf-sandbox --bins` exit 0; nextest `--lib --bins --tests` under `xvfb-run -a` 1769 passed, 6
skipped, exit 0, no difference from `expected-failures-current.json`; rustdoc `-D warnings
--document-private-items` of `viewer-qt` exit 0; no public type changed, so no fuzz check was owed;
`tools/state.sh launch` exit 0, 37 figures banded and 0 outside; `cargo test -p conformance
--no-fail-fast` exit 0, 486 passed.
