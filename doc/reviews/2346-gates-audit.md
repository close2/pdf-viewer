# 2346 — The gates audited: does each measure what it claims

A read-only review of main at `1acbe1ef0`, worked in the worktree `pdf-viewer-audit6`. Nothing was
built and no gate ran. The question was whether each gate principle 2 names measures what it says
it measures, and can fail. Those gates are cold open, time to first page, page turn, memory
high-water, and cold bring-up as its own gate. The same question was put to the conformance crate's
gates. For each gate the review asked three things. How many samples does it take, and under which
lock and load ceiling? Can one reading pass or fail a merge by its spread alone? Can "not judged"
become the normal state? The evidence is the code, the band files, and the logs of the post-merge
train and round 2323.

The findings are in `2346-gates-audit/findings.json`: 15 findings, 5 high, 4 medium and 6 low.
Reviews 2307 to 2343 and 2038 were checked for overlap. Review 2309's P01 asked that the train judge
the launch clocks, and A1130 answered it, so this review takes that as built and does not file it
again. No owner question was needed.

## What the gates measure

| gate | figure | samples | statistic | declined when |
|---|---|---|---|---|
| launch, clocks | cold and warm open, first page warm and cold, bring-up, script stage, turn | 9 children (`SAMPLES`) | quickest | load over the ceiling after 3 tries, calibration probe, disk, wait share, carve-out |
| launch, counted | `read_kib`, `read_calls`, the instruction counts | 1 child, or 1 callgrind run | the reading | never (valgrind absent: NOT COUNTED, green) |
| launch, memory | `open_anon_mib` | 1 child, small pages | the reading | never |
| launch, memory | `peak_anon_mib` | 1 first-page child less the median of 9 bring-up children | the difference | never |
| turn | turn, seventh, step | 3 children of 5 rounds | quickest of fit children | load, device busy, calibration, clock level |

## Findings

- **Q01 (high).** `peak_anon_mib` fails because of the driver, not the program. The figure
  subtracts one run-level median, and the whole median moves between runs. On the train of
  2026-11-27, all nine bring-up children read 1.0 to 1.6 MiB below every earlier median. Three rows
  went outside at once, while their first pages read what they always read. This is the AN001-BPC
  case the brief names, and it covers every row with a narrow band.
- **Q02 (high).** The load ceiling is 48, but this user's processes run on 32 CPUs. The VM lists 48
  vCPUs with no siblings. The launch gate has declined nothing for load since the train began, and
  the bands were taken at loads of 6.5 to 10.5.
- **Q03 (high).** A run that judges nothing is green. The turn gate's last train read "33 figures
  banded, 0 judged, 0 outside". No tool counts judged against banded across runs.
- **Q04 (high).** The train's single exit was non-zero on all of its last 25 runs. In that state, a
  new regression changes nothing that anybody reads.
- **Q05 (high).** Two rows of `fixed-documents.toml` are lost: two headers are missing, and the
  parser lets a key overwrite itself.
- **Q06 (medium).** The clock rule bands bimodal sets and outliers. The turn band for
  `22060_A1_01_Plans.pdf` passes a figure 60% above its lower mode. On OpenGL, the first page of
  `xfa_filled_imm1344e.pdf` passes a doubling.
- **Q07 (medium).** The clock gates and their retakes run at nice 19. `batch.sh` says a timing gate
  runs at the caller's priority.
- **Q08 to Q12, Q14.** These are conformance gates that test a proxy. Q08: the ledger's test
  evidence is the substring `fn name(`. Q09: a ratchet's bound is compared with today, never with
  the parent commit. Q10: `round_numbers` catches one spelling. Q11: `contains("trap 1")` also
  matches `trap 13`. Q12: two tests pass where they test nothing. Q14: seven self-tests pass on a
  printed sentence.
- **Q13 (low).** Some memory bands pass a rise of a quarter. One is a band the notebook took and
  this machine never re-took. Others are half-mebibyte roundings around figures that are steady to
  the kibibyte.
- **Q15 (low).** The meaning of two environment variables depends only on whether they are set.

## What holds

- The instruction-count bands are argued at ±1% and are steady.
- The cold bring-up band rests on six quiet readings within 4%.
- `turn_path` checks each row's command count against a witness that the machine cannot move, and
  that check always fails.
- A machine with no band directory fails by name.
- `tools/conformance/tests/` has no `#[ignore]`. A missing `doc/md` panics instead of skipping.

## Fix groups, in order

1. **G1, the memory figures judge the program** (Q01, Q13): measure first, then change what is
   judged.
2. **G3, a gate's verdict is legible** (Q03, Q04, Q15): a judged floor, and one line for each
   section.
3. **G2, the clocks are taken under the conditions their bands state** (Q02, Q06, Q07).
4. **G4, the band files parse what they say** (Q05): small, and can go first.
5. **G5, the conformance gates test the property** (Q08 to Q12, Q14).

## Read and not read

- **Read:** `launch_path.rs` and `turn_path.rs` (their judging, the load ceiling, the device
  subtrahend); `tools/state.sh`'s `walk`, `run`, `section_launch` and `section_turn`;
  `tools/batch.sh`'s `run` and its clock gates; `tools/bounded.sh`'s niceness;
  `tools/bands.sh`'s gate arguments; every band file and every machine band file; ADRs 1851 and
  3577; `fixed_documents.rs`'s parser; `ledger.rs`'s `missing_site`; `round_numbers.rs`; the
  train's logs and results since 2026-11-20; round 2323's launch logs.
- **Read through a census of their text**, with each cited line checked: the per-test verdicts of
  `tools/conformance/tests/`.
- **Not read in full:** `tests/batch.rs` and `tests/bounded.rs`, which were read at the header level;
  ADRs 0281, 0884, 0916, 2664 and 3934 beyond what the code cites; `toolkit-launch`'s harness.
