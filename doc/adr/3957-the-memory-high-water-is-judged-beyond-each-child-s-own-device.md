# 3957 — The memory high-water is judged beyond each child's own device, as a median of nine

Session 2347. Status: **accepted**. Context: review 2346 findings Q01 and Q13; CLAUDE.md principle 2
(memory high-water is a gate); ADRs 2667, 3577, 1902. The bands in `doc/checks/launch-path.toml`
are unchanged.

`peak_anon_mib` was one first-page child's anonymous high-water less the median of nine children
that only brought a device up. That median moved as a block between runs. On the train of
2026-11-27 15:13 all nine read 11.4 to 12.0 MiB, against 12.7 to 13.2 before. Three rows went
outside together while their first pages read what they always read. ADR 3577's median removes a
child-to-child spread, but a separate set of children cannot remove a shift that belongs to the
run.

**Measured first**, by a script the session worked in `~/scratch/agent/r2347/mem/`. Six runs of
main's launch binary were taken one after another at load averages of 19 to 157. Each run held, nine
times interleaved: one bring-up child, and for each of the six rows one first-page child and one
child of the new phase `first-page-device-first`. That phase brings the device up before the
document thread starts and reads the high-water between the two. Run-to-run spread of each candidate
figure, in MiB (AN001-BPC, WTPDF, ISO 32000-2, bug1815476, xfa_filled, opt_demo):

| figure | spread over six runs |
|---|---|
| today: one child less the run's device median | 0.75, 0.49, 0.93, 7.93, 1.08, 1.28 |
| median of nine first pages less the device median | 0.67, 0.80, 0.71, 1.42, 0.68, 0.79 |
| one child less its own device | 1.43, 2.02, 1.77, 8.86, 0.79, 1.99 |
| **median of nine, each less its own device** | **0.30, 0.69, 0.63, 0.86, 0.29, 0.65** |

The device's own share in a child correlates only weakly with the rest of that child's allocation
(+0.08 to +0.29), so one child less its own device is no steadier than before. What steadies the
figure is the median, and its subtrahend has to come from the same children. Every run of the
chosen figure lies inside its row's band. The narrowest edges are 0.37 MiB, WTPDF's bottom, and
0.55, xfa_filled's top. Today's figure came 0.09 under AN001-BPC's top edge in the same runs.

**The decision.** Every row's memory figure is the median, over `MEMORY_SAMPLES` = 9 children of
`first-page-device-first+small-pages`, of each child's anonymous high-water less what that child
had allocated once its device was up. The run-level device median and its nine children are gone.
The per-row figure costs nine children where it cost one, a few seconds a row. The clock children
keep the launch's own order, the device beside the document thread, so no clock figure changes.

What it does not settle (Q13): `bug1815476.pdf`'s band, 33.0 to 53.5, is wide enough to pass a
rise of a quarter. The steadier figure now reads 38.2 to 39.0, so a re-take can narrow the band.
By the brief the bands stay as they are, and the re-take is left to `tools/bands.sh`.
