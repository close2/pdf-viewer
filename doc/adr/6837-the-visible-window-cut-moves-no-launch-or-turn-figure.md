# 6837 — The visible-window cut moves no launch or turn figure, read page by page

Session 2829. Status: **accepted**. Settles the two gates ADR 6757's commit left at 101. Context: ADR 6757
(the cut), ADR 6765 (`bug1815476`'s launch bands moved on `main`), ADR 6766 (the ISO page 101 step band),
ADRs 1519, 2660. Habit: a turn or launch miss is a regression until a page-by-page reading says otherwise.

## What was measured

Two copied builds of the launch and turn test programs, with their workers and their examples: the branch,
and the same tree with `crates/pdf-model/src` put back at the branch's base `35126809f` (the cut and the
divided page's boundary taken out, nothing else). `main`'s four later commits touch no file under
`crates/pdf-model/src`, so the pair differs by the cut alone. The runs alternated the two under `walk.lock`.
The one-minute load stayed between 17 and 233 for the round's five hours, so no clock here is a judged figure.

**Launch** (`launch_path`'s ignored test, the counted half, under the `--clock` hold; release, with
`launch_heap` and the script stage's example built, a 12 GiB tree; four runs, base, branch, branch, base). Both builds read the same three figures outside the bands, and only those,
on every run: `bug1815476.pdf`'s first frame 44 334.8 thousand instructions on the base and 44 336.4 on
the branch, its live heap 27.811 and 27.822 MiB, its high-water 25.21 and 25.38 MiB. These are the figures
ADR 6765 found `main` had already moved, and the bands its commit wrote (43 891 .. 44 780, 25.03 .. 30.63,
22.0 .. 28.5) hold both. Every other figure of the six documents was inside on both builds. Round 2819's
101 was its release build killed by a 6 GiB tree, not a figure.

**Turn** (`turn_probe`, the gate's own child, five rounds a child, for the three rows round 2819's gate
judged outside). The heavy-walk queue gave one clocked child in an hour (base, ISO page 101 at load 127:
turn 31.0, seventh 30.7, step 8.08 ms, the step outside ADR 6766's band on the tree without the cut). So the
pairs were taken as user instructions under `perf stat -e instructions:u`, ABBA per row, thousand millions:

| row | base | branch | base |
|---|---|---|---|
| ISO 32000-2 p101 | 11.03 | 9.36, 10.26 | 10.59 |
| `personwithdog` p1 | 17.79 | 17.54, 19.10 | 20.22 |
| `issue19802` p1 | 10.46 | 9.74, 8.81 | 10.50 |

One tree's own spread is about a tenth, because a child that waits on the device spins, and the waits grow
with the load. Even so, the branch is under the base beside it in every pair. None of the three pages holds
a raster near 64 MiB. On them the cut costs one length comparison per `Do` (`visible::window` returns at
`image.data.len() <= FLOOR`). The divided page's boundary is read only past `MAX_DASHES` (`dash_bound::dashing`).

## The decision

1. **The cut moves no launch figure.** The two builds agree to 0.01 % on the counted figures and fail the
   same three, and every reading of those three lies inside `main`'s retaken bands.
2. **The cut moves no turn figure on the three rows.** Their marks reach it only through a comparison,
   their lists and CPU pixels are the base's (ADR 6757), and the branch did not execute more than the
   base in any pair. ISO page 101's step stays ADR 6766's: outside at a busy machine's load on either
   tree. `personwithdog`'s and `issue19802`'s misses in round 2819's run were taken at loads 20 to 115.
3. Round 2819's commit can merge, rebased onto `main` at or after `dff643fd3`, whose bands it needs.

## Consequences

- No band is moved here and no code is changed. The ISO page 101 step band stays ADR 6766's: read outside
  at a busy machine's load on either tree, waiting for a quiet retake.
- The gate run on this tree judged `issue19802`'s step 5.04 ms against 3.20 .. 4.77 at load 22 to 36.
  The branch executed fewer instructions than the base on that page in both pairs, so the miss is the
  machine's. It is not retaken here: a band set at that load would hold a busy machine's figure.
- `drawn_while_read`'s divided reading failed once in the gate run, on `bug1771477.pdf`'s resident
  rasters (4 029 976 bytes divided, 4 182 320 whole). It failed once in two runs on the base too, without
  the cut, and passed twice on the branch. It is intermittent and comes before this commit, and it is
  left in the record's list.
