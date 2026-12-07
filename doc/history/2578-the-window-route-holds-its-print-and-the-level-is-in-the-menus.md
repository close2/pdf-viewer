# 2578 — The window route holds its print, and the level is in the restrictions menus

2026-12-07, worked in the worktree `pdf-viewer-lane6`, on branch `round-2578` at `ce1838bce`.
Record 2574's three items left, in its order; the owner on printing ("omitted text of input
fields ... should never happen").

- ADR 4829, the C ABI's window route. `Window::print` asks `viewer_host::printing::hold` over every
  page before it owes `QUORRA_OWED_PRINT`. `refuse` and a "Do not" say the losses and end the print;
  `ask` owes one question, answered by `quorra_window_answer`. A C caller sets the level with
  `QUORRA_POLICY_PRINT_LOSSES` (10), which is in the header and the C# constants. No entry point was
  added. Tests: `viewer-ffi` `window::print_losses_tests` (four). Three of them failed on the old
  route (it owed `PRINT` at once), and the plain page, their control, passed. The C program's
  `--losses` mode now also drives a window at each level, and `a_c_program_drives_the_abi` reads
  its lines.
- ADR 4829, the menus. `Act::PrintingWithLosses` / `ActLevel::PrintLosses` join the machine's acts
  in `viewer_host::Restrictions`, and `WindowState::print_losses` is gone. GTK's menu button, Qt's
  menu bar, the C window's `quorra_window_restriction_*` and `viewer-ui`'s card all build from
  `Restrictions::rows`, so the row is in each. GTK needed only its action name. Tests: GTK
  `the_level_picked_in_the_restrictions_menu_is_the_one_the_job_is_held_at`, Qt `print_losses`'
  three tests now set their level through the menu row, the C window's menu test, and
  `viewer-ui`'s card test lists the act's four levels.
- ADR 4830, the load-dependent test. `hostile_host_reads`'s replies test now times 12 500 and
  50 000 replies, the quickest of three each, and asserts a ratio under eight. Alone it read 4.1
  (559 ms against 135 ms). With `popup`'s set of shown windows planted back as a `Vec` (a scan),
  it read 11.4 and failed. The plant was reverted.
- Left: moving the count off the window's thread if a measurement asks for it (ADR 4797);
  `viewer-ui`'s window has no paper route, so its row changes nothing there yet.

**Gates.** These ran over pdf-model, viewer-host, viewer-gtk, viewer-qt, viewer-ffi, viewer-ui,
viewer-confined and viewer-device. fmt 0. Workers built 0. nextest `--lib --bins --tests -j 8` under
`xvfb-run`: 4655 run, 4654 passed, 1 failed. The failure was `settings::tests::what_names_nothing`,
which used policy 10 as a number naming nothing; it now uses 11, and the rerun passed 0. clippy
`-D warnings --all-targets` 0 on its third run: the first two caught test-helper lints, which
were fixed. The gnu lint 0. The C program's drive: 10 of 10 pass. rustdoc `-D warnings` private of
the five viewer crates 0. Fuzz `cargo check --bins` 0. Conformance 0 once this paragraph was
written (1 before: `records`). The difference from `expected-failures-current.json` (empty) is
none.
