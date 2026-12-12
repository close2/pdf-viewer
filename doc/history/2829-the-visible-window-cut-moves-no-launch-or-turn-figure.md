# 2829 — The visible-window cut moves no launch or turn figure

Lane 3, `round-2829`: round 2819's commit rebased onto `main` at `35126809f`, and this record. ADR 6837.

**The question.** Round 2819's `final.sh` left `turn_path` at 101 (six figures on ISO 32000-2 p101,
`personwithdog`, `issue19802`) and `launch_path` at 137. So the cut (ADR 6757) could not merge until each
miss was read page by page.

**The method.** The launch and turn programs, their workers and examples, built twice in release: the
branch, and the branch with `crates/pdf-model/src` at `35126809f` (the cut alone). The copies ran
alternately under `walk.lock`, at loads 17 to 233.

**Launch.** Four runs, ABBA, `--clock` hold. Every counted figure of the six documents agrees to 0.01 %.
Both builds fail the same three: `bug1815476`'s first frame 44 334.8 / 44 336.4 thousand instructions, live
heap 27.811 / 27.822 MiB, high-water 25.21 / 25.38 MiB. ADR 6765 found `main` had moved these, and
`dff643fd3`'s bands hold all three. Round 2819's 137 was a 6 GiB tree killing the link.

**Turn.** The clock queue gave one child in an hour, so the pairs are `perf stat` user instructions, ABBA
per row. The branch was under the base beside it in every pair: ISO p101 9.36 and 10.26 against 11.03 and
10.59 thousand million, `personwithdog` 17.54 and 19.10 against 17.79 and 20.22, `issue19802` 9.74 and
8.81 against 10.46 and 10.50. On these pages the cut is one length comparison per `Do`.

**`drawn_while_read`.** It failed once in this round's run, on `bug1771477.pdf` read in pieces (resident
rasters 4 029 976 against 4 182 320 whole). The cut cannot reach that page: its raster is under the 64 MiB
floor. Re-run alone, the branch passed twice. The base, without the cut, passed once
and failed once on the same page, so the failure is intermittent and comes before the cut.

**Merge.** 2819 + 2829 can merge onto `main` at or after `dff643fd3`. **Ledger.** No clause touched
(14.11.2.1 implemented, unchanged).

**Gates.** `final.sh`, 42 packages, release programs built outside the hold: fmt 0, clippy 0, bins 0,
Windows lint 0, nextest 0, doc 0, conformance 100 (this record's Gates paragraph, then a draft; re-run
after, 0), fuzz 0, corpus 0, `raster_golden` 0, `drawn_while_read` 101 (above), release build 0,
`turn_path` 101 (judged outside: `issue19802`'s step 5.04 against 3.20 .. 4.77, and the Type 3 page's step,
which ADR 6766 read on `main`; ISO p101 and `personwithdog` not judged for load), `launch_path` 101
(`bug1815476`'s three, inside `main`'s bands). The ADR and this record changed during the run; no code did.

**Left, in order.** (1) ADR 6758's decode copy out of the worker's region (not started). (2) The strip's
whole-image pixmap for a photograph shown whole (ADR 6758). (3) The ISO p101 step band's quiet retake
(ADR 6766). (4) `bug1771477`'s divided raster account, if it recurs.
