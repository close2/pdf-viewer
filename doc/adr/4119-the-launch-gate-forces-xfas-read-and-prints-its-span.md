# 4119 — The launch gate can force XFA's read, and prints its span on the timeline

Session 2421. Status: **accepted**. Commits ADR 4099's probe as an instrument of the gate and
re-runs its measurement on the gate's own children after ADR 4107's cuts. Amends ADR 1544's
timeline by two milestones. Context: `CLAUDE.md` principle 2; ADRs 1544, 1902, 2667, 3918, 3957,
4099, 4107; `doc/todo/78` section 6. Cites no clause of its own: the read is ISO 32000-2 §12.7.9
and Annex K's resource, merged by XFA 3.3 chapter 4, and nothing it returns changed.

## 1. The instrument

`PDFVIEWER_LAUNCH_XFA_READ` (`crates/viewer-ui/tests/launch_path.rs`, `XFA_READ`) starts, in
every first-page child, a thread beside the document thread that opens the file a second time
and calls `pdf_model::xfa::merged`. It is ADR 4099's probe with one change: the second open holds
the file through `FileBytes::on_disk`, read where its offsets point, as the gate's own open does,
and not as one `std::fs::read` of the whole file. So the read's figure no longer carries a second
copy of the file's bytes (1.0 MiB on `xfa_dhl_shipment`, 2.9 on `xfa_filled_imm1344e` in ADR
4099). The thread is joined after the frame's clock. Its start and end are the child's
`xfa_began_ms` and `xfa_ended_ms`, and its outcome is `xfa_outcome` (`nodes-<n>`, `no-resource`,
or why it stopped). The timeline prints them as two milestones, "XFA's read begins" and "XFA's
read, open and merge done", wherever the read ran. **A run with the variable set judges no
figure, and says so at its top**, because no band was taken with the read in it (ADR 4120).

## 2. The measurement

Release build of `7851b12e9` plus this change. The driver is ADR 4099's appendix, unchanged. Per
document and arm (without the read, with it forced), interleaved: the memory child
(`first-page-device-first+small-pages`, the gate's `peak_anon_mib` unit), then the cold
first-page child after the gate's drop (`fincore` read 0 bytes left in all 144). There were two
sittings of nine on 2026-11-30, at one-minute loads of 23 to 44. Under that load the bring-up
read 60 to 250 ms against the machine's `bring_up_ms` band of 43.9 .. 65.3. So each child's read
is set against its own device, on one timeline.

| document | `peak_anon_mib` without / with, MiB | read span, fastest / median ms | device up, fastest / median ms | read ends after page one's join |
|---|---|---|---|---|
| `xfa_dhl_shipment` | 1.89 .. 3.15 / 15.68 .. 19.57 | 63.3 / 95.3 | 68.7 / 98.5 | 10 of 18, by 26.9 ms at their median, 67.0 at most |
| `xfa_filled_imm1344e` | 1.51 .. 2.80 / 7.64 .. 10.45 | 42.4 / 64.3 | 72.3 / 100.1 | 0 of 18 (median 38.2 ms before) |
| `xfa_issue13679` | 1.49 .. 3.00 / 10.47 .. 14.09 | 40.2 / 52.4 | 63.3 / 85.3 | 0 of 18 (median 32.8 ms before) |
| `xfa_bug1718740` | 1.33 .. 2.88 / 6.45 .. 9.36 | 27.9 / 36.7 | 64.5 / 87.4 | 0 of 18 (median 51.8 ms before) |

The read adds, at each sitting's median, 16.0 and 16.1 MiB on dhl, 7.3 and 7.6 on imm1344e, 11.0
and 10.4 on issue13679, and 6.1 and 6.3 on bug1718740. ADR 4099's figures were 26.4 to 27.1, 19.4
to 19.6, 16.2 to 16.3 and 12.4 to 13.0. ADR 4107's cuts and the second copy taken out account for
the fall. *Page one's join* is the later of the device and page one's interpretation. A read that
ends past it is what a generated page one would wait for before its layout started. Whether the
thread slows the producer's page one was not separable from the load: each arm's median
`first_page_ms` moved by −29 to +30 ms between sittings, with and without the read alike.

## 3. What it answers

ADR 4099 asked whether the read still outlasts the device on the worst form after the cuts. On
the gate's children it does in about half of them. dhl's read is as long as the bring-up, with a
fastest of 63.3 ms against a fastest device of 68.7, and ended after page one's join in 10 of 18
children. On the other three forms it ended 33 to 52 ms before the device at the median, and never
after it. ADR 4120 decides on these figures, and ADR 4121 restates imm1344e's band.
