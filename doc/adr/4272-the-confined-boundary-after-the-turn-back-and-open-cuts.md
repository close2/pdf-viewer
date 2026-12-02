# 4272 — The confined boundary after the turn back's and the open's cuts

Session 2458. Status: **accepted**. Context: ADR 4256 (the first measurement and its verdict),
ADRs 4269 (the turn back finds the list the host drew), 4270 (the worker starts beside the
device's bring-up), 4271 (the open is answered before page one is interpreted); `doc/questions/A1128`
(option 2: the default switch waits until the confined host is inside its bands). It cites no clause
and moves no ledger row.

## How it was read

`examples/confined_against_in_process`, ADR 4256's instrument with ADR 4270's change, six runs per
document, the arms alternated and the first arm alternated by run, on the RX 580 under the code's
own lock. **One sitting of three arms**, under one `--clock` hold of the heavy-walk lock that queued
72 minutes behind another round's launch gate: the final tree, ADR 4269's cut alone (`cut1`), and the
final tree again. **The machine was not quiet**: the one-minute load was 27 to 36 through the
sitting (other rounds' builds), against ADR 4256's 4.8, and the first final arm ran beside this
round's own build of the launch gate, stopped two minutes in; the second final arm is the one judged
here, and its in-process arm is itself out of four bands it holds on a quiet machine. The final
arm's every reading is below and the other arms' medians after them; a sitting is reproduced by the
example's own command, `--runs 6` over the seven documents named in the tables.

An earlier sitting (09:24, load 18 to 25) measured ADR 4269's cut alone and the first construction of
ADR 4271, whose worker died on every run of `bug1815476.pdf` (ADR 4271 has why). Its `turn_back_ms`
boundaries were +2.11 (BPC), +0.93 (WTPDF), +4.83 (EC3), +1.66 (PDF32000_2008), against ADR 4256's
+18.80, +9.98, +15.95, +7.97.

## The readings, the final tree

**PDF20_AN001-BPC.pdf** (ms; memory in MiB)

| figure | in process | confined | medians, boundary |
|---|---|---|---|
| `cold_open_ms` | 2.83, 2.23, 2.76, 2.56, 2.62, 2.81 | 3.52, 3.67, 3.85, 3.56, 2.49, 3.87 | 2.69 → 3.62, +0.93 |
| `first_page_ms` | 44.76, 30.99, 46.40, 45.37, 44.75, 48.18 | 36.09, 39.06, 55.83, 42.19, 46.72, 48.62 | 45.06 → 44.45, -0.61 |
| `turn_ms` | 14.06, 9.60, 13.41, 13.42, 13.59, 13.31 | 12.50, 12.17, 16.49, 15.12, 14.26, 16.04 | 13.42 → 14.69, +1.27 |
| `turn_ahead_ms` | 10.63, 7.20, 9.85, 10.16, 9.84, 10.11 | 10.79, 8.93, 7.87, 10.40, 9.13, 9.01 | 9.98 → 9.07, -0.92 |
| `turn_back_ms` | 8.03, 6.18, 7.54, 7.22, 7.52, 5.04 | 9.80, 6.15, 6.15, 9.49, 7.26, 8.02 | 7.37 → 7.64, +0.27 |
| `peak_mib` | 92.1, 92.4, 92.5, 92.1, 94.8, 92.1 | 98.8, 98.3, 98.8, 100.0, 99.3, 100.4 | 92.25 → 99.08, +6.83 |
| `worker_anon_mib` | — | 4.7, 4.7, 4.6, 4.6, 4.7, 4.7 | 4.68 |
| `worker_start_ms` | — | 6.03, 7.74, 5.98, 7.56, 6.22, 6.25 | 6.24 |
| `worker_wait_ms` | — | 0.00, 0.00, 0.00, 0.00, 0.00, 0.00 | 0.00 |

**Well-Tagged-PDF-WTPDF-1.0.pdf** (ms; memory in MiB)

| figure | in process | confined | medians, boundary |
|---|---|---|---|
| `cold_open_ms` | 5.27, 5.84, 5.49, 5.62, 4.47, 4.51 | 4.81, 6.90, 4.65, 4.80, 4.85, 4.90 | 5.38 → 4.83, -0.55 |
| `first_page_ms` | 66.96, 57.40, 57.38, 52.60, 49.47, 49.39 | 73.49, 80.30, 54.89, 58.31, 54.18, 59.59 | 54.99 → 58.95, +3.96 |
| `turn_ms` | 11.44, 12.41, 13.38, 13.31, 11.33, 11.43 | 15.68, 18.93, 15.90, 18.77, 15.26, 16.28 | 11.93 → 16.09, +4.16 |
| `turn_ahead_ms` | 9.88, 11.91, 10.62, 11.76, 10.95, 11.12 | 15.10, 14.06, 13.78, 14.15, 12.41, 13.22 | 11.04 → 13.92, +2.89 |
| `turn_back_ms` | 3.94, 4.35, 4.00, 5.06, 3.98, 4.06 | 7.40, 7.41, 4.61, 5.11, 4.84, 4.61 | 4.03 → 4.97, +0.95 |
| `peak_mib` | 104.4, 106.0, 105.3, 106.0, 103.9, 104.1 | 114.2, 116.2, 113.7, 117.2, 115.9, 116.4 | 104.82 → 116.04, +11.23 |
| `worker_anon_mib` | — | 7.9, 7.9, 7.9, 7.9, 7.7, 7.9 | 7.86 |
| `worker_start_ms` | — | 7.84, 10.17, 5.78, 6.72, 6.53, 6.27 | 6.63 |
| `worker_wait_ms` | — | 0.00, 0.00, 0.00, 0.00, 0.00, 0.00 | 0.00 |

**ISO_32000-2_sponsored_EC3.pdf** (ms; memory in MiB)

| figure | in process | confined | medians, boundary |
|---|---|---|---|
| `cold_open_ms` | 17.70, 16.70, 15.03, 16.32, 16.62, 19.32 | 19.01, 18.58, 20.89, 16.64, 17.20, 18.13 | 16.66 → 18.35, +1.69 |
| `first_page_ms` | 61.62, 55.25, 52.57, 53.75, 56.80, 58.69 | 65.68, 64.05, 66.26, 59.62, 60.77, 65.59 | 56.02 → 64.82, +8.80 |
| `turn_ms` | 12.68, 12.65, 12.44, 13.87, 14.11, 15.64 | 21.33, 15.93, 15.57, 17.94, 19.47, 17.39 | 13.28 → 17.66, +4.39 |
| `turn_ahead_ms` | 8.47, 10.29, 7.92, 9.42, 9.26, 8.57 | 11.19, 12.04, 11.20, 16.16, 14.66, 11.05 | 8.92 → 11.62, +2.70 |
| `turn_back_ms` | 7.08, 6.95, 7.11, 7.12, 7.11, 6.90 | 9.45, 9.96, 9.23, 14.07, 9.55, 9.68 | 7.10 → 9.61, +2.52 |
| `peak_mib` | 115.2, 116.0, 117.2, 115.4, 117.4, 115.2 | 134.3, 132.9, 134.1, 135.4, 132.6, 132.9 | 115.70 → 133.49, +17.79 |
| `worker_anon_mib` | — | 25.2, 25.5, 25.1, 25.5, 25.5, 25.5 | 25.49 |
| `worker_start_ms` | — | 7.75, 6.64, 5.98, 6.28, 7.42, 6.44 | 6.54 |
| `worker_wait_ms` | — | 0.00, 0.00, 0.00, 0.00, 0.00, 0.00 | 0.00 |

**bug1815476.pdf** (ms; memory in MiB)

| figure | in process | confined | medians, boundary |
|---|---|---|---|
| `cold_open_ms` | 1.72, 1.85, 1.67, 2.39, 2.41, 2.35 | 2.05, 2.37, 2.35, 2.68, 2.78, 2.52 | 2.10 → 2.44, +0.34 |
| `first_page_ms` | 77.26, 88.61, 86.50, 81.77, 78.66, 90.41 | 88.66, 75.34, 81.32, 93.53, 84.78, 87.16 | 84.14 → 85.97, +1.83 |
| `peak_mib` | 143.7, 140.6, 142.9, 152.4, 139.5, 153.0 | 122.2, 120.6, 119.5, 119.0, 121.9, 120.8 | 143.28 → 120.69, -22.59 |
| `worker_anon_mib` | — | 36.4, 36.4, 35.5, 35.4, 35.4, 35.5 | 35.49 |
| `worker_start_ms` | — | 7.81, 12.30, 8.23, 8.31, 7.85, 6.37 | 8.04 |
| `worker_wait_ms` | — | 0.00, 0.00, 0.00, 0.00, 0.00, 0.01 | 0.00 |

**xfa_filled_imm1344e.pdf** (ms; memory in MiB)

| figure | in process | confined | medians, boundary |
|---|---|---|---|
| `cold_open_ms` | 1.88, 2.72, 2.83, 2.61, 2.52, 2.60 | 2.26, 2.06, 2.47, 2.99, 3.08, 2.67 | 2.61 → 2.57, -0.04 |
| `first_page_ms` | 25.94, 34.28, 37.54, 37.07, 33.58, 38.11 | 28.65, 29.71, 42.72, 32.92, 36.35, 36.17 | 35.67 → 34.55, -1.13 |
| `peak_mib` | 77.3, 77.9, 77.4, 77.3, 77.6, 77.6 | 87.5, 87.3, 87.2, 85.1, 87.4, 87.3 | 77.53 → 87.29, +9.77 |
| `worker_anon_mib` | — | 2.1, 2.1, 2.1, 2.1, 2.1, 2.1 | 2.08 |
| `worker_start_ms` | — | 8.84, 8.05, 6.34, 7.53, 7.82, 6.67 | 7.68 |
| `worker_wait_ms` | — | 0.00, 0.00, 0.00, 0.00, 0.00, 0.00 | 0.00 |

**opt_demo.pdf** (ms; memory in MiB)

| figure | in process | confined | medians, boundary |
|---|---|---|---|
| `cold_open_ms` | 1.29, 1.22, 1.35, 1.36, 1.28, 1.10 | 1.32, 1.53, 1.42, 1.33, 1.90, 1.68 | 1.29 → 1.48, +0.19 |
| `first_page_ms` | 43.15, 42.61, 42.75, 45.94, 46.48, 35.16 | 45.08, 43.94, 42.72, 40.71, 46.83, 37.77 | 42.95 → 43.33, +0.38 |
| `peak_mib` | 81.2, 81.1, 81.8, 81.1, 81.0, 81.7 | 89.5, 89.2, 92.1, 89.2, 91.2, 90.9 | 81.15 → 90.21, +9.05 |
| `worker_anon_mib` | — | 2.1, 2.1, 2.1, 2.1, 2.1, 2.1 | 2.07 |
| `worker_start_ms` | — | 7.76, 7.41, 6.36, 9.36, 6.52, 6.43 | 6.96 |
| `worker_wait_ms` | — | 0.00, 0.00, 0.01, 0.00, 0.00, 0.00 | 0.00 |

**PDF32000_2008.pdf** (ms; memory in MiB)

| figure | in process | confined | medians, boundary |
|---|---|---|---|
| `cold_open_ms` | 37.32, 38.53, 37.71, 39.65, 41.77, 44.72 | 42.35, 39.07, 49.01, 68.27, 38.24, 44.25 | 39.09 → 43.30, +4.21 |
| `first_page_ms` | 53.48, 55.02, 54.27, 56.21, 58.78, 72.39 | 66.52, 61.84, 70.26, 89.98, 59.09, 69.22 | 55.62 → 67.87, +12.25 |
| `turn_ms` | 10.71, 9.43, 10.25, 10.43, 10.62, 10.75 | 14.23, 15.33, 14.25, 16.84, 13.00, 13.48 | 10.52 → 14.24, +3.71 |
| `turn_ahead_ms` | 8.74, 8.71, 10.00, 9.61, 9.15, 8.87 | 15.32, 11.85, 12.09, 12.40, 13.24, 11.71 | 9.01 → 12.24, +3.23 |
| `turn_back_ms` | 4.23, 4.38, 4.25, 4.43, 4.22, 4.43 | 4.93, 5.72, 5.07, 5.25, 4.87, 5.14 | 4.31 → 5.10, +0.79 |
| `peak_mib` | 97.3, 97.5, 98.1, 98.9, 97.5, 98.3 | 108.9, 108.7, 108.7, 108.7, 109.1, 109.3 | 97.80 → 108.84, +11.03 |
| `worker_anon_mib` | — | 13.5, 13.4, 13.4, 13.5, 13.5, 13.5 | 13.46 |
| `worker_start_ms` | — | 6.44, 6.93, 7.45, 7.72, 7.10, 10.22 | 7.28 |
| `worker_wait_ms` | — | 0.00, 0.00, 0.00, 0.00, 0.00, 0.00 | 0.00 |

## The medians of the sitting, by arm (the boundary, confined minus in process, ms)

| figure | document | ADR 4256 (main) | `cut1` | final |
|---|---|---|---|---|
| `turn_back_ms` | BPC, WTPDF, EC3, 2008 | +18.80, +9.98, +15.95, +7.97 | +1.10, +1.64, +2.89, +0.90 | +0.27, +0.95, +2.52, +0.79 |
| `cold_open_ms` | BPC, WTPDF, EC3 | +9.88, +15.99, +20.74 | +12.04, +17.40, +22.26 | +0.93, -0.55, +1.69 |
| `cold_open_ms` | bug1815476, xfa, opt_demo, 2008 | +40.31, +9.03, +9.92, +5.43 | +42.10, +10.63, +10.85, +22.55 | +0.34, -0.04, +0.19, +4.21 |
| `turn_ms` | BPC, WTPDF, EC3, 2008 | +1.38, +3.25, +3.61, +2.92 | +2.69, +4.57, +3.16, +3.46 | +1.27, +4.16, +4.39, +3.71 |
| `turn_ahead_ms` | BPC, WTPDF, EC3, 2008 | +0.01, +2.43, +2.01, +2.43 | +0.37, +2.17, +2.70, +2.31 | -0.92, +2.89, +2.70, +3.23 |

`worker_start_ms` is 5.8 to 12.3 ms on every document, and `worker_wait_ms` 0.002 to 0.005 ms: the
start is wholly inside the device's bring-up, and what was the open's fixed 9 to 10 ms is off it.

## The verdict

Against the RX 580's bands, the final confined medians: `turn_back_ms` **in** on BPC (7.64 against
3.98 .. 7.79), WTPDF (4.98 against 3.25 .. 5.18) and EC3 (9.61 against 5.88 .. 10.6); `cold_open_ms`
in on WTPDF (4.83) and EC3 (18.35), out on BPC (3.62 against 1.48 .. 2.40), `bug1815476.pdf` (2.44
against 1.39 .. 2.19) and `opt_demo.pdf` (1.48 against 0.61 .. 1.00), where the in-process arm of
the same sitting is out on BPC and `opt_demo.pdf` too (2.69, 1.29) and the boundary is +0.93, +0.34
and +0.19 ms; `turn_ahead_ms` in on all three; `turn_ms` in on WTPDF (16.09 against 9.86 .. 16.3),
out on BPC (14.69 against 8.22 .. 12.9, in-process 13.42, also out) and on EC3 (17.67 against
10.2 .. 17.2, in-process 13.28).

**Not every figure is inside its band, so the switch is not yet argued.** What is left:

1. **The forward turn's boundary, +1.3 to +4.4 ms**, unchanged by these cuts and the one figure out
   whose in-process arm is in (EC3). A forward turn decodes a page the host has never held, so
   ADR 4269 does not reach it; what is in it — the list's encode and decode, the frame's crossing, and
   the device's uploads of glyph outlines two pages share, which across the boundary come back as new
   `Arc`s — is to be profiled before a cut is chosen. Interning shared objects across frames is the
   cut ADR 4256 named for the last of these.
2. **A quiet sitting**: the open's and the turn back's boundaries are now inside the sitting's noise,
   and a verdict on BPC and `opt_demo.pdf`, whose in-process arm was out of its own band, needs the
   load ADR 4256 had.
3. `first_page_ms`'s boundary (+0.4 to +12.3 ms) is not judged, for ADR 4256's reason.
