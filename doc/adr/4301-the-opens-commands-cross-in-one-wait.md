# 4301 — The open's commands cross in one wait

Session 2464. Status: **implemented**. Context: ADR 4272 (the open's boundary, out of band on BPC,
`bug1815476.pdf` and `opt_demo.pdf`), ADR 4289 and record 2462 (the open's difference between two
trees left uncleared), ADR 4270 (the worker starts beside the device's bring-up), ADR 4271, ADR 0812;
`doc/questions/A1128`. It cites no clause and moves no ledger row.

## 1. The worker's lookup costs nothing on the clock

Record 2462 suspected the lookup: its before arm named the worker by `PDF_VIEW_WORKER`, and its after
arm found the worker beside the host. The lookup is `pdf_sandbox::beside::program`, at most three `stat`
calls. It runs on the thread that starts the worker beside the device's bring-up. It was measured with
the same binaries, the worker named against found, alternated, six runs, at a load of 24 falling to 16
(`examples/confined_against_in_process --runs 1`, once with `PDF_VIEW_WORKER` set to the
worker beside it and once without). Confined `cold_open_ms` medians, named → found: BPC
3.358 → 3.340, `bug1815476.pdf` 3.194 → 3.337, `opt_demo.pdf` 1.683 → 1.570, EC3 19.94 → 22.68.
The in-process arm, which no lookup touches, moved 22.03 → 18.30 on EC3 in the same sitting.
`worker_wait_ms` was 0.002 to 0.005 in both arms. The worker's start is wholly inside the device's
bring-up, so nothing about finding the worker reaches the open, and there is nothing to cut.

## 2. The open's split

`examples/confined_against_in_process` now prints the open in parts. `open_settle_ms` is
`Viewer::new` and `Restrict` in process, and the empty viewport and `Restrict` across the boundary,
which take two exchanges. `open_file_ms` is `FileBytes::on_disk`. `open_command_ms` is the `Open`
itself. `round_trip_ms` is one exchange that changes nothing, off the clock. One sitting, six runs,
load 7 to 8 (`--runs 6`). Boundary medians:

| document | `cold_open_ms` | settle | file | command | one round trip |
|---|---|---|---|---|---|
| BPC | +0.522 | **+0.352** | +0.000 | +0.163 | 0.171 .. 0.317 |
| bug1815476 | +0.576 | **+0.420** | +0.006 | +0.147 | 0.140 .. 0.300 |
| opt_demo | +0.611 | **+0.382** | +0.003 | +0.218 | 0.185 .. 0.403 |
| WTPDF | −0.320 | **+0.345** | −0.002 | −0.610 | 0.147 .. 0.249 |
| EC3 | +0.672 | +0.278 | +0.001 | **+0.375** | 0.191 .. 0.239 |

The largest part on four of the five documents is the settling. It is two exchanges that do almost
nothing, and each costs a round trip: the time the worker sits idle while the host reads an answer
and writes the next command. The open's own crossing is about one more round trip.

## 3. The cut: `Confined::handle_all`

The decision: `Confined::handle_all` writes every command of a run before it reads the first answer.
`quorra-confined` and the instrument send the empty viewport, the reader's policies, `Restrict`,
`Oversize` and `Open` as one run. The worker answers frames in the order they arrive, so it does
exactly what one `handle` per command would have it do. Every answer is read, even after a
refusal, so the conversation stays in step. It is for commands whose answers are small: nothing is
read until everything is written. A drawing command goes through `handle`. The test is
`an_open_sent_with_the_commands_before_it_is_answered_as_they_are_one_at_a_time`. It was written
before the method existed, so its first failure was a compile failure and not a wrong answer.

Rejected:

- **A worker that starts with no viewport.** That would drop one exchange, but it would change
  what every host that opens without a `Resize` is drawn, including two dozen tests' starts
  and four examples.
- **Sending the settling from the starting thread, off the clock.** In the window the settling
  already runs beside the device on the loading thread. Moving it in the instrument alone would
  move a cost the window still pays.

## 4. The A/B

Both arms named their worker, alternated, six runs, load 21 falling to 11 (the instrument at `--runs 1` from each tree, the tree before the cut kept as copies of its two
binaries). Confined
`cold_open_ms` medians before → after: BPC 2.846 → 2.720, bug1815476 2.726 → 2.518, opt_demo 1.707
→ 1.472, WTPDF 5.522 → 5.261, EC3 18.08 → 17.45. The boundary against the same tree's in-process
median, before → after: BPC +0.67 → +0.55, bug1815476 +0.51 → +0.41, opt_demo +0.71 → +0.33, WTPDF
+0.42 → +0.10, EC3 +0.61 → −0.14. The saving is 0.13 to 0.26 ms, less than the settling's 0.35. The
worker still performs the commands one after another, and the host still waits once.

## 5. The verdict, and what is left

The confined medians against the RX 580's bands: WTPDF 5.26 against 3.51 .. 5.49, **in**. EC3 17.45
against 12.6 .. 19.9, **in**. BPC 2.72 against 1.48 .. 2.40, **out**, with in-process 2.17 in.
`bug1815476.pdf` 2.52 against 1.39 .. 2.19, **out**, with in-process 2.11 in. `opt_demo.pdf` 1.47
against 0.61 .. 1.00, **out**, but in-process 1.14 is out too. The sitting was not quiet. **The switch
is not argued.** What is left of the open's boundary is the run itself, +0.35 to +0.57 ms on the
three small documents: about one round trip, plus the worker's own work on the three commands. The
next step is to profile the worker's side of one run, meaning where the time between a frame's
arrival and its answer goes, before a cut is chosen. A verdict on BPC and the two pdf.js files then
needs a quiet sitting.
