# 4256 — The confined boundary, measured against the in-process window

Session 2455. Status: **accepted**. Context: `doc/questions/A1128` (option 2 after measuring option
1: the confined host the default across the windows and the C ABI, `--in-process` the stated
choice), ADR 0597 (the boundary's first price: 1.1 ms of spawn and confinement, 1.8 ms of crossing on
173 kB, 40–53 ms on the 19.2 MB specification), ADR 0812 (the document crosses as its descriptor),
ADR 0725 (the host draws the marks on its device), ADR 1969 (the A/B in one sitting), ADR 4244 (the
worker reads ahead when its host rests). It cites no clause and moves no ledger row.

## 1. How the document crosses

**Already as a descriptor, and not as bytes.** A1128's owed item names "a descriptor and `mmap`
rather than a copy". ADR 0812 built the descriptor half: `quorra-confined` opens the file with
`FileBytes::on_disk`, `Command::Open` carries the length, the open file rides beside the frame with
`SCM_RIGHTS`, and the worker holds it as `FileBytes::from_handle` and reads where the document's
offsets point through `pread64`. ADR 0597's 40–53 ms was the pipe copy that this replaced, and
`tests/confined.rs`'s `a_document_open_on_disk_crosses_as_a_descriptor_and_draws_the_same_page`
holds it. Only a document held in memory (a test's bytes, an extracted attachment opened in place)
still crosses whole.

**No `mmap` is added.** It would put a new system call with a descriptor argument in the worker's
filter, and the reading in section 2 gives it nothing to win: the cold open of the largest document
costs the confined arm what the small documents do over the in-process arm, so the crossing does not
grow with the file. `pread64` reads the trailer, the table and page one, as the in-process window
does.

## 2. What the boundary costs

`crates/viewer-ui/examples/confined_against_in_process.rs` runs `tests/launch_path.rs`'s sequence in
both shapes on the RX 580, each reading a fresh process on a copy whose page cache was dropped, the
arms alternated and the first arm alternated by run, six runs in one sitting. The device is brought
up before the clock in both arms and held through the code's own lock (ADRs 2664, 2675). Every
reading (`peak_mib` is the host's `VmHWM` plus the worker's; `worker_anon_mib` the worker's `RssAnon`
at its last frame). The sitting ran at a
one-minute load of 4.8; the queued `--clock` hold had waited 75 minutes behind the train's
single-threaded walk, so this one ran outside it, beside nothing but that walk, and two earlier
sittings at loads of 4 and 13, taken before two fixes to the example (a zero viewport before the
confined open, as `quorra-confined` sends it, and the in-process arm's first viewer dropped before
its second), agree with it on every turn and on the open's fixed part; the first of them, which let
the worker read page one inside its open, put `bug1815476.pdf`'s confined open at 85 ms.

**PDF20_AN001-BPC.pdf** (ms; memory in MiB)

| figure | in process | confined | medians, boundary |
|---|---|---|---|
| `cold_open_ms` | 2.42, 2.04, 2.14, 2.16, 2.00, 2.37 | 13.23, 11.50, 11.65, 11.90, 13.34, 12.15 | 2.15 → 12.03, +9.88 |
| `first_page_ms` | 40.52, 39.66, 36.92, 35.72, 38.71, 41.07 | 52.55, 48.99, 45.69, 48.74, 46.71, 46.51 | 39.18 → 47.73, +8.54 |
| `turn_ms` | 11.17, 12.05, 11.07, 10.72, 11.66, 12.15 | 12.67, 14.57, 12.91, 12.66, 13.16, 12.41 | 11.42 → 12.79, +1.38 |
| `turn_ahead_ms` | 9.77, 10.35, 10.03, 9.83, 8.69, 10.12 | 10.10, 10.22, 9.46, 10.42, 9.65, 9.79 | 9.93 → 9.94, +0.01 |
| `turn_back_ms` | 6.15, 4.78, 6.10, 5.82, 5.39, 6.17 | 24.07, 25.75, 23.54, 25.52, 23.93, 25.46 | 5.96 → 24.76, +18.80 |
| `peak_mib` | 91.6, 92.2, 94.7, 93.4, 91.5, 96.0 | 99.0, 100.8, 100.6, 99.4, 102.0, 99.2 | 92.83 → 99.98, +7.15 |
| `worker_anon_mib` | — | 4.7, 4.6, 4.7, 4.6, 4.6, 4.6 | 4.63 |

**Well-Tagged-PDF-WTPDF-1.0.pdf** (ms; memory in MiB)

| figure | in process | confined | medians, boundary |
|---|---|---|---|
| `cold_open_ms` | 5.14, 4.91, 5.30, 4.43, 4.55, 4.32 | 23.13, 21.89, 19.55, 22.83, 18.94, 19.08 | 4.73 → 20.72, +15.99 |
| `first_page_ms` | 61.66, 61.56, 62.15, 54.92, 53.69, 52.80 | 69.11, 88.96, 68.19, 83.14, 61.24, 65.56 | 58.24 → 68.65, +10.41 |
| `turn_ms` | 15.97, 16.78, 13.52, 11.95, 13.53, 12.23 | 16.62, 16.92, 17.16, 17.51, 15.07, 16.11 | 13.52 → 16.77, +3.25 |
| `turn_ahead_ms` | 12.90, 13.92, 12.10, 10.54, 11.40, 10.46 | 14.44, 13.65, 16.76, 14.57, 13.92, 13.52 | 11.75 → 14.18, +2.43 |
| `turn_back_ms` | 4.78, 4.74, 4.43, 3.88, 4.42, 3.80 | 13.35, 15.02, 14.31, 16.20, 13.31, 14.51 | 4.42 → 14.41, +9.98 |
| `peak_mib` | 105.5, 109.4, 110.0, 110.3, 109.6, 108.1 | 116.4, 118.5, 117.4, 117.8, 116.6, 117.8 | 109.53 → 117.58, +8.05 |
| `worker_anon_mib` | — | 7.7, 7.9, 7.9, 7.9, 7.7, 7.8 | 7.85 |

**ISO_32000-2_sponsored_EC3.pdf** (ms; memory in MiB)

| figure | in process | confined | medians, boundary |
|---|---|---|---|
| `cold_open_ms` | 16.01, 16.14, 16.29, 16.91, 16.17, 17.44 | 35.26, 41.52, 36.64, 36.35, 40.81, 37.31 | 16.23 → 36.97, +20.74 |
| `first_page_ms` | 56.10, 57.31, 61.14, 57.21, 58.65, 57.98 | 77.36, 89.48, 70.19, 71.83, 83.16, 86.77 | 57.64 → 80.26, +22.61 |
| `turn_ms` | 14.09, 14.50, 15.21, 14.75, 15.31, 14.05 | 17.30, 18.82, 16.07, 17.91, 18.57, 18.78 | 14.63 → 18.24, +3.61 |
| `turn_ahead_ms` | 9.68, 10.24, 9.02, 8.99, 11.62, 9.58 | 10.70, 12.28, 11.12, 12.51, 11.66, 11.62 | 9.63 → 11.64, +2.01 |
| `turn_back_ms` | 7.74, 8.95, 7.82, 8.91, 7.83, 7.33 | 20.88, 21.07, 25.18, 23.23, 26.49, 24.32 | 7.83 → 23.77, +15.95 |
| `peak_mib` | 121.0, 119.6, 119.0, 119.4, 120.8, 121.1 | 134.8, 134.2, 133.9, 128.9, 136.0, 134.1 | 120.19 → 134.16, +13.97 |
| `worker_anon_mib` | — | 25.5, 25.5, 25.5, 25.2, 25.3, 25.5 | 25.49 |

**bug1815476.pdf** (ms; memory in MiB)

| figure | in process | confined | medians, boundary |
|---|---|---|---|
| `cold_open_ms` | 1.67, 1.83, 1.89, 1.81, 1.94, 1.64 | 43.82, 41.76, 42.50, 43.27, 35.92, 38.91 | 1.82 → 42.13, +40.31 |
| `first_page_ms` | 81.80, 78.29, 77.28, 71.07, 82.76, 82.96 | 93.25, 91.27, 88.97, 85.58, 83.15, 87.92 | 80.05 → 88.45, +8.40 |
| `peak_mib` | 144.4, 144.4, 146.5, 152.4, 146.1, 142.1 | 121.7, 122.1, 122.3, 122.3, 123.4, 121.0 | 145.22 → 122.17, -23.05 |
| `worker_anon_mib` | — | 34.6, 36.4, 35.4, 35.4, 35.6, 35.9 | 35.48 |

**xfa_filled_imm1344e.pdf** (ms; memory in MiB)

| figure | in process | confined | medians, boundary |
|---|---|---|---|
| `cold_open_ms` | 1.88, 1.77, 1.75, 1.86, 1.99, 1.89 | 13.21, 9.58, 10.69, 11.11, 10.54, 11.35 | 1.87 → 10.90, +9.03 |
| `first_page_ms` | 32.01, 28.43, 32.08, 27.68, 32.34, 40.33 | 40.65, 39.12, 37.71, 38.19, 35.72, 38.87 | 32.04 → 38.53, +6.49 |
| `peak_mib` | 78.7, 78.6, 78.8, 78.8, 78.8, 79.1 | 86.4, 86.5, 86.4, 86.6, 86.5, 86.6 | 78.81 → 86.49, +7.68 |
| `worker_anon_mib` | — | 2.0, 2.0, 2.0, 2.0, 2.0, 2.0 | 2.00 |

**opt_demo.pdf** (ms; memory in MiB)

| figure | in process | confined | medians, boundary |
|---|---|---|---|
| `cold_open_ms` | 0.98, 0.79, 0.89, 1.00, 1.21, 1.13 | 11.32, 11.02, 11.57, 10.03, 8.94, 10.81 | 0.99 → 10.91, +9.92 |
| `first_page_ms` | 33.48, 32.16, 34.85, 35.05, 38.76, 33.68 | 45.30, 46.24, 44.83, 46.18, 41.21, 43.42 | 34.27 → 45.06, +10.80 |
| `peak_mib` | 83.0, 82.4, 82.8, 82.5, 84.2, 84.5 | 90.6, 92.3, 90.5, 90.5, 90.6, 90.7 | 82.90 → 90.57, +7.66 |
| `worker_anon_mib` | — | 2.1, 2.1, 2.1, 2.1, 2.1, 2.1 | 2.05 |

**PDF32000_2008.pdf** (ms; memory in MiB)

| figure | in process | confined | medians, boundary |
|---|---|---|---|
| `cold_open_ms` | 42.60, 42.13, 42.24, 43.13, 44.08, 46.74 | 55.20, 48.65, 46.41, 55.78, 47.93, 46.92 | 42.87 → 48.29, +5.43 |
| `first_page_ms` | 65.63, 65.23, 68.01, 67.44, 67.03, 70.19 | 82.62, 73.07, 69.77, 80.54, 68.50, 71.54 | 67.24 → 72.31, +5.07 |
| `turn_ms` | 12.67, 12.49, 13.51, 13.95, 12.82, 12.85 | 16.02, 14.63, 15.48, 14.83, 17.07, 16.05 | 12.83 → 15.75, +2.92 |
| `turn_ahead_ms` | 11.67, 11.64, 10.95, 11.72, 10.40, 10.54 | 14.24, 13.52, 13.53, 12.82, 14.65, 13.93 | 11.30 → 13.73, +2.43 |
| `turn_back_ms` | 5.33, 5.34, 5.28, 5.39, 5.28, 5.37 | 13.59, 12.91, 14.51, 13.03, 13.92, 12.53 | 5.34 → 13.31, +7.97 |
| `peak_mib` | 101.4, 100.8, 102.1, 101.6, 101.6, 101.3 | 109.4, 109.2, 109.0, 108.9, 108.1, 108.4 | 101.49 → 108.94, +7.45 |
| `worker_anon_mib` | — | 13.5, 13.5, 13.5, 13.4, 13.6, 13.5 | 13.53 |

## 3. The verdict

Judged against the RX 580's file (`doc/checks/machines/epyc-7301-32-rx580-vulkan/launch-path.toml`),
the confined medians:

| figure | BPC | WTPDF | EC3 | the rest |
|---|---|---|---|---|
| `cold_open_ms` | 12.03 against 1.48 .. 2.40: **out** | 20.72 against 3.51 .. 5.49: **out** | 36.97 against 12.6 .. 19.9: **out** | bug1815476 42.13 against 1.39 .. 2.19, opt_demo 10.91 against 0.61 .. 1.00: **out** |
| `turn_ms` | 12.79 against 8.22 .. 12.9: in | 16.77 against 9.86 .. 16.3: **out** by 0.5 | 18.24 against 10.2 .. 17.2: **out** by 1.0 | no band |
| `turn_ahead_ms` | 9.94 against 6.93 .. 14.4: in | 14.18 against 8.69 .. 17.8: in | 11.64 against 7.19 .. 13.0: in | no band |
| `turn_back_ms` | 24.76 against 3.98 .. 7.79: **out** | 14.41 against 3.25 .. 5.18: **out** | 23.77 against 5.88 .. 10.6: **out** | no band |

**`first_page_ms` is not judged here**: the gate's figure overlaps the open with the device's
bring-up (ADR 1531), and this one brings the device up first, so the boundary's +5 to +23 ms is an
upper bound on what it adds to a window whose open runs beside 44 to 65 ms of bring-up. **Memory is
not judged either**: the gate bands the host's anonymous memory beyond its device (`peak_anon_mib`),
which this does not read; what it does read is that the worker holds 2.0 to 35.5 MiB of anonymous
memory, the document's state, and that the two processes' high-waters together come to 7 to 14 MiB
more than the one process's on every document but `bug1815476.pdf`, where they come to 23 MiB less.

**The large document costs the boundary least**: 22.5 MB of `PDF32000_2008.pdf` adds 5.4 ms to the
open, where 5.6 kB of `opt_demo.pdf` adds 9.9. The crossing does not grow with the file; the fixed
part of the open does.

## Consequences

- **The default switch may not be made on these figures**, and A1128's option 2 waits on two cuts,
  in this order:
  1. **The turn back, out by two to three times its band.** The in-process window draws the page it
     kept from the same `DisplayList`, whose paths, samples and ramps are the `Arc`s the device's
     resource caches are keyed by (`render-raster`'s `cache.rs`), so the turn back uploads nothing.
     Across the boundary every frame decodes a fresh list, interned within the frame and nowhere
     else (`protocol/display_list.rs`), so the same page comes back as new `Arc`s and the device
     uploads it whole again: 8 to 19 ms. The host must hand back the list it already decoded for a
     page the worker kept, or intern shared objects across frames, so that a kept page is the same
     `Arc` on the host as it is in the worker. The forward turns' +1.4 to +3.6 ms is the same miss on
     the glyph outlines two pages share, and the same cut is the first thing to measure it against.
  2. **The open's fixed 9 to 10 ms**, out on every row. ADR 0597 measured 1.1 ms of spawn and
     confinement; this is the spawn of a 22 MB worker, its confinement and its greeting, before the
     descriptor crosses. A window starts its worker on the open's thread today; started at the
     process's first instruction, beside the device's bring-up, it leaves the open's clock. And
     `bug1815476.pdf`'s open costs the worker 40 ms more than the in-process window's 1.8 ms, which
     is a cost of its own to find before it is cut.
- `examples/confined_against_in_process` is the instrument the next round re-runs after each cut;
  `tests/launch_path.rs` stays the in-process window's gate until the default changes.
- The confined host's launch path prints what the in-process one does (`--trace=launch`: the
  worker's start, the document opened in the worker, the first frame presented), so no figure was
  added to it.
