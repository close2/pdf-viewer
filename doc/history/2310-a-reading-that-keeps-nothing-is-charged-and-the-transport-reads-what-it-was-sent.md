# 2310 — A reading that keeps nothing is charged, and the transport reads what it was sent

Lane `gwg`, 2026-11-28. Review 2307's groups G2 and G1, each finding's test written first and seen
to fail. ADRs 3929, 3930 and 3931; `doc/questions/Q1135`.

- **S04** (ADR 3929). `a_fan_out_of_forms_that_mark_nothing_is_ended_by_name` (40 levels of
  `/F Do /F Do`) ran 120 s and was killed. A nested reading that adds nothing to the list or the
  readback now charges its operators to `MAX_BARREN_OPERATIONS` (2^20); past it, a reading already
  found to keep nothing (same stream, hiding state and text rendering mode) is skipped and reported
  by name, and the page goes on. The test ends in 5.3 s under `dev` and draws the form after the
  fan-out; its control (12 levels) reports nothing. `examples/barren_work_census` read 50 144 corpus
  documents (74 108 of 103 320 listed reached in the wall): the largest charge is 239 385, the next
  21 390, a margin of 4.4 and 49. A fuzz seed, `form_fan_out_barren.pdf`, in
  `fuzz/seed_nested_content.py`. Because this amends the owner's ADR 1809, Q1135 asks to keep it.
- **S16** (ADR 3930). One video unit adds at most a second to its run's wall. Before the cap the
  unit test's `u32::MAX` ticks at time scale 1 gave 4 294 967 296 s.
- **S02** (ADR 3931). A frame's payload grows as its bytes arrive. Before, a worker that claimed
  `MAX_MESSAGE` and sent 16 bytes raised the host's peak by 2 096 788 KiB, and now it raises it by
  less than 16 MiB. The fake worker is `stream-witness`'s new `CLAIM` request, and the tests are in
  `tools/stream-witness/tests/host_frames.rs`.
- **S03** (ADR 3931). At most `MAX_RESOURCE_REQUESTS` (4 096) requests reach the broker per frame
  waited for, and the rest are answered with nothing. Before, all 10 000 reached it.

**Gates.** All over `-p pdf-model -p pdf-render -p render-cpu -p render-raster -p confined-transport
-p viewer-confined -p pdf-media-worker -p viewer-host -p conformance -p stream-witness`:
- fmt 0 and clippy `-D warnings --all-targets` 0;
- `cargo build -p pdf-sandbox --bins` 0, then nextest `--lib --bins --tests` 5220 of 5221. The one
  failure was this round's ADR draft naming a path outside the tree, and the wording is fixed. The
  failures equal `expected-failures-current.json`'s (none);
- rustdoc `-D warnings --document-private-items` 0, `cd fuzz && cargo check --bins` 0, and
  `cargo test -p conformance --no-fail-fast` 0.

**Launch** (`state.sh --round 2310 turn launch`): 36 figures banded, 0 outside. **Turn**: the
first two runs had 2 and 3 figures outside. An A/B of `turn_path`'s release binary, main's tree
against this one, alternately under the lock, cleared them page by page. `issue14415.pdf` turn was
30.49 and 34.37 ms on main, and 42.95, 33.27 and 32.48 ms here. `issue19802.pdf` was 16.38 and
17.40 against 27.12, 17.10 and 16.93. This tree's last run was 33 of 33 judged and 0 outside. The
slow runs were the loaded ones, with `seventh` and `step` slow as well, and neither reads a content
stream.
