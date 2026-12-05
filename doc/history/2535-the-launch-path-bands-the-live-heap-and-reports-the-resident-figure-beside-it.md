# 2535 — The launch path bands the live heap, and reports the resident figure beside it

2026-12-05, worktree `pdf-viewer-lane3` on main at `89b5d29a9`. The owner's `A1865`, option 2.

- **The instrument (ADR 4533).** Two figures per row, banded: `open_heap_mib`, the most bytes the
  open holds allocated at once, and `peak_heap_mib`, the most the open and page one hold beyond the
  device — bytes asked of `GlobalAlloc` less bytes freed, counted by C8's
  `counting_allocator.rs`. They are counted in `viewer-ui`'s example `launch_heap`, which runs the
  gate's own sequence (`tests/launch_sequence/mod.rs`, moved out of `launch_path.rs` and included by
  both), spawned by the gate's `run_child` with its children's pinning, five per figure, the median
  banded. `open_anon_mib` and `peak_anon_mib` keep their bands and are reported as the coarser figures.
- **The allocator's own cost, measured first.** Installed in the gate's binary (counting only in its
  memory children), it moved the instruction counts of the binary's own object by 2.5% to 3.7% —
  AN001 open 1934.7 → 1982.7 thousand, `opt_demo` 319.6 → 331.3 — and seven figures left their bands
  with the program unchanged; the warm open's clock showed nothing (twelve interleaved children of
  each build on three documents, load 67). So it lives in a program of its own, and the gate's
  counts read as before (1934.8, 9795.3 on AN001).
- **The retake**: five direct runs of the gate's counted half, rule as the file states, rounded to a
  hundredth; the open's count was identical in all 25 children of every row, page one's moved at most
  1.2%. The table is ADR 4533 section 5. Nothing else in the check file moved.
- **What it does not see**: the driver's and the Vulkan loader's allocations, which are the C
  library's, memory the device maps, thread stacks, and what glibc keeps after a free;
  `peak_anon_mib` and `bring_up_anon_mib` still show those.
- **Tools**: `state.sh launch`, `batch.sh` (`build-launch-heap`) and `bands.sh` build the example;
  conformance's merge-build reader learns that an example is owed a build even in the gate's own
  package (`SPAWNED_EXAMPLES`, planted).
- **Ledger**: no row moves; the change cites no clause. **Question**: none.

**Gates.** fmt 0; clippy `--all-targets` of `viewer-ui` and `conformance` clean, `-D warnings` stopped
by two `too_many_lines` in `pdf-model` from main's `17ab8976c`; rustdoc 0; nextest 674 of 680, the
six a worker not yet built (five media tests, passing once `pdf-media-worker` was) and this record's
first draft; `conformance` 0; `state.sh --round 2535 launch` exit 0, 49 figures banded, 0 outside.

**Trap.** A global allocator is the binary's: a counting one installed for one child's figure runs
its bookkeeping in every child of that binary, and a callgrind count of the binary's own object
counts it.
