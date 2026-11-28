# 2309: The launch path audited against "nothing eager"

**Owed.** The brief asked for a read-only audit of main at `71bc0ea6d` against `CLAUDE.md`
principle 2, in four parts: page one's path traced; what crept onto it since 2026-11-01; the
`script_first_run_ms` miss round 2302 reported; and whether the gate measures what principle 2 names.

**Found.** `doc/reviews/2309-launch-path-audit.md` and its `findings.json` hold ten findings: two high,
five medium and three low. Nothing was fixed.

- **The clock half of the launch gate is judged at no merge** (P01). The post-merge train runs the
  counted half, and no merge round runs `t2-launch_path`.
- **`script_first_run_ms` doubled** from about 1.6 ms to 2.7 to 3.7 ms (P02). It is a regression to
  find, in `373e7eb6a..fcd1d05b`, and `dcb4b71ca` is the untested suspect: `matrix2d.js` evaluated in
  every realm's bridge. The machine's reboot on 2026-11-19 is the competing explanation.
- **Gate gaps** (P03, P04, P10): the script stage has no counted figure; quorra's window stages are in
  no banded figure; the shader cache is always warm.
- **Eager work on the window thread** (P05 to P08): the chrome faces before the event loop, the
  panel's lists before page one's render, the sound-helper lookup before the open, and the poster
  scan at the first `Resize`.
- **Page labels** (P09): the whole number tree is flattened to label page one.

Since 2026-11-01 little has crept onto the path. Every addition is listed in the review's section 2.

**Premise.** Round 2302 said main read 3.0 to 3.7 ms unjudged. That held as the counted half's
per-child readings, which are not a quickest of nine. The judged readings are in the review's section 3.

**Asked.** Q1130: where the launch clocks are judged now that no merge round runs them.

**Gates.** None ran. The brief made this a read-only round with no `cargo`, no gate and no clock,
because disk was the machine's limit and the clock lanes were full. The change adds two review files,
one question file and this record, and touches no crate. The record and question gates in
`cargo test -p conformance` are owed to the train.

**Habit.** A counted-half log prints the script stage's per-child readings. A band is judged on the
quickest of nine clocked children. Compare a band only with a judged line ("the quickest of its own
first-page children").
