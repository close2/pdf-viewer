# 2442 — Every form is decided once at any depth, and a culled form says its depth

Round 2442, in the worktree `pdf-viewer-lane3`, on main at `8d70bd70c`. It took the three gaps that
rounds 2433 and 2437 left in the form-reading scan. ADRs 4203 and 4204; Q1580 unused.

- **Gap 1, still open: `decide` past a scan depth of 64.** The recursive scan answered no past
  `MAX_FORM_DEPTH` without remembering it, and that no went up the chain to every form above. So a
  hundred-level `/F Do /F Do` fan-out was read at each of its 2^64 paths. The test was killed at
  90 s on main, as was the same fan-out painting behind a disjoint clip. **The fix** (ADR 4203):
  `scan` reads one stream and returns the forms it invokes, and `decide` walks them on a heap stack
  of frames. Cycles are found as Tarjan's components, which is ADR 4167's provisional construction
  in its standard form. Both tests pass in 10 ms.
- **Gap 2, still open: a culled form that reaches the bound.** A sixty-five-level fan-out painting
  behind a disjoint clip reported nothing on main, where unclipped it reports the depth. ADRs 4076,
  0793 and 4104 agree on the answer (ADR 4204): the refusal at the bound is a report and not a
  mark, so such a form does not leave only marks. It is read once per label and per `Bound`
  (`culled_reading`), since everything it invokes is culled too. The test fails on main and passes
  here; the two culling controls pass unchanged.
- **Gap 3, not open: `TJ` under no font.** A fan-out showing `[(AA) -120 (BB) 3.5 <4142>] TJ [] TJ`
  under no font at level thirty ended in 0 ms on main. The content reader hands every array over
  null-bracketed, so that shape is the only one. The test is kept. Its count, 3 × 2^30, is a count
  of strings, because `text::show` counts each string it could not draw. This round's first
  expectation, one per operator, was wrong.

**Fuzz.** Round 2437's slow unit took 70 ms through the release fuzz binary. The ten-minute run over
a copy of 2437's corpus: 0 oom, 0 timeouts, 0 crashes, coverage 9952 to 10213, no artifact and no
slow unit.

**Gates.** Over `-p pdf-model`: fmt 0, clippy `-D warnings --all-targets` 0 (after two
`saturating_add`s), rustdoc 0. `cargo build -p pdf-sandbox -p pdf-media-worker -p quorra-sound
-p pdf-transform --bins` 0. Nextest of pdf-model and 27 reverse dependents: exit 0, 7866 passed,
failures 0 against 0 expected. `cargo test -p conformance`: 101 on this record's placeholder only
(`records`), and 0 once it was filled; 0 again on the final source with the 8.10.1 ledger row
naming the four tests.

**Launch.** Counted once on the final source: exit 0, 37 figures banded, 0 outside.
