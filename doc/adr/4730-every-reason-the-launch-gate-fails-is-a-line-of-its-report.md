# 4730 — Every reason the launch gate fails is a line of its report

Session 2563. Status: **implemented**. Context: ADRs 1851 (a figure outside its band is named on a report line),
3934, 4729.

## The defect

`tools/state.sh launch` keeps only the lines of `viewer-ui`'s `launch_path` gate that open `launch-path:`. ADR 1851
put every figure outside its band on such a line, but every *other* reason the gate fails — a counted script stage
whose first run did not finish, a child that said nothing, a profile not written, a high-water not read — was
pushed to `complaints` and reached only the final `assert!`'s panic message, which the filter drops. Four runs in
two days exited 101 printing a table whose summary read "0 outside", and a reader had to rerun the gate unfiltered
to learn that the script stage had not finished (record 2558, round 2559's `rg-launch.log`).

## The decision

1. **Before the band loop, every complaint gathered so far is printed as `launch-path: FAILED <reason>`**, a reason
   over several lines joined onto one (`failure_line`), and the summary line gains `<n> failed otherwise`. The band
   loop's own complaints are already lines of their own (ADR 1851), so nothing is said twice.
2. **The section's filter also keeps `panicked at`**, so that a panic the gate did not foresee — an assertion in a
   helper, a child phase's own panic — names its file and line rather than leaving a bare 101.
3. **The counted stage's verdict is a function of its line** (`read_counted_stage`), and three tests that run in
   every workspace test run hold it: a first run that did not finish becomes a `launch-path:` line naming the row
   and saying "did not finish"; a finished run is the figure; a banded row that ran no script is a complaint.

`tools/batch.sh` reads the summary line by its opening words, which are unchanged.
