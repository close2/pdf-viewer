# 2508 — The window holds its inputs while printing, artifacts are silent, the bus gets no NUL, timers are budgeted

A building round on main at `f6fd95276`, worked in the worktree `pdf-viewer-lane5`. It answers four
high findings of the audits 2473, 2481 and 2483. Each one first had a failing test on main.

- **2473-W01 (ADR 4351).** The GTK window held only a key and a menu entry, and only while a page
  drew. `Host::print_job` now spans the grant to `Printing::Finish`. `Host::holding` is asked by
  every input: key, menu, wheel, pointer, tool buttons (`press_a_tool`) and a tab chosen. A dropped,
  chosen or arriving file waits in `Arrivals` until the job ends. On main the dropped file opened
  mid-job; `chrome_tests::a_print_job_holds_a_drop_a_press_and_a_tool_button_until_it_ends` now
  passes.
- **2481-A01 (ADR 4352).** `tree::silences_below`: nothing under an `Artifact` element is published
  or spoken in a header's name (Table 375). The rule is in the tree, not in `viewer_core`'s walk,
  and the ADR says why. Ledger row 14.8.4.8.7 gained the code and the test.
- **2481-A02 (ADR 4353).** `tree::bus_safe` runs over every node of the finished update. It replaces
  U+0000 with U+FFFD in label, description, value and language, counts each run's
  `character_lengths` again, and says the count in the page's status group. On main eleven strings
  carried a NUL. The real-bus test was not run.
- **2483-J01 (ADR 4354).** `run_timers` is held to the sequence budget, and a stopped tick resumes
  where it stopped. A debt at `SCRIPT_SHARE` (2) keeps timers to half the window's time, and
  `timer_due` waits it out. A timer is let go, and said, after `OVERLONG_RUNS` (3) runs in a row
  past `MAX_TIMER_RUN` (50 ms). On main one tick ran 6 420 ms.

**Left.** Script timer ticks during a GTK print job (they are not an input, so W01 does not hold
them). The finding's bus test for A02. Neither path is on launch or turn: the timers run on ticks,
the tree builds when an assistive technology reads it, and the print hold is one flag.

**Gates.** fmt and clippy `-D warnings --all-targets` over pdf-model, viewer-core, viewer-host,
viewer-accessibility, viewer-gtk, viewer-ui, viewer-qt, pdf-script-worker, viewer-confined and
viewer-ffi: 0. nextest `--lib --bins --tests` of the same set under `xvfb-run -a`: 5163 passed, and
the failures equal the empty manifest. rustdoc `-D warnings --document-private-items` of the
touched crates: 0. `cargo test -p conformance`: 0 after two timer defaults were marked
`// not a repair:` (ADR 3477's census). No public type changed, so the fuzz check was not owed.
