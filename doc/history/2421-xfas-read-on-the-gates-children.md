# 2421 — XFA's read measured on the gate's children, and kept off the launch path

A measure round on main at `7851b12e9`, in the worktree `pdf-viewer-lane5`. ADRs 4119 to 4121; ADR
4122 and Q1496 unused.

- **The instrument.** ADR 4099's uncommitted probe is now the launch gate's
  `PDFVIEWER_LAUNCH_XFA_READ`: a thread beside every first-page child's open reads, opens and
  merges the form, holding the file through `FileBytes::on_disk` (no second copy of its bytes),
  and the timeline prints "XFA's read begins" and "XFA's read, open and merge done". A run with it
  set judges no figure and says so (ADR 4119).
- **Measured**, release build, ADR 4099's driver, two sittings of nine, both arms interleaved,
  every cold child read cold (`fincore` 0 in 144), loads 23 to 44 (bring-up 60 to 250 ms):
  dhl's read 63.3 ms fastest, 95.3 median, against a device of 68.7 / 98.5, ending after page
  one's join in 10 of 18; imm1344e 42.4 / 64.3, issue13679 40.2 / 52.4, bug1718740 27.9 / 36.7,
  each 0 of 18. The read adds 16.0, 7.4, 10.7 and 6.2 MiB to `peak_anon_mib`.
- **Verdict** (ADR 4120): not wired. Nothing reads what the read returns until the layout is
  built, so wiring it is eager work page one does not need. On dhl it would make a generated
  page one wait, by 27 ms at the median where it does. ADR 4099's open question is closed.
- **The band** (ADR 4121): imm1344e's `peak_anon_mib` was 1.0 .. 3.0 and is now 1.5 .. 3.0. It
  is the file's allocation rule over seven gate figures, each a median of nine, 1.88 to 2.41 MiB.
  With the read the band would be 6.5 .. 12.0, left for the wiring round to re-take.
- `doc/todo/78` section 6 carries the gate-children table and the restated verdict, ADR 4099 a
  pointer line, and `xfa::merged`'s doc comment the new ADRs.

Ledger: no row moved. No code the read runs changed, and no clause was touched.

**Gates.** fmt 0 and clippy `-D warnings --all-targets` 0 on `-p pdf-model -p viewer-ui`;
`pdf-sandbox --bins` 0; nextest `--lib --bins --tests` of `pdf-model` and `viewer-ui`, 3444 passed,
none failed, and `expected-failures-current.json` is empty for them; rustdoc
`--document-private-items` of both 0; `cargo test -p conformance` 0, 488 passed (a first run, before this
paragraph, failed `records` on this record alone). The counted launch, the gate's counted half under `tools/bounded.sh`,
was 0, with 37 figures banded and 0 outside; imm1344e's `peak_anon_mib` read 2.742. `state.sh
launch`'s clock walk waited an hour for both lanes and was stopped. No fuzz check: no public type
changed.
