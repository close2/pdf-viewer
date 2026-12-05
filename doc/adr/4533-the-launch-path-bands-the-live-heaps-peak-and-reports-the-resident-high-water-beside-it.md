# 4533 — The launch path bands the live heap's peak, and reports the resident high-water beside it

Session 2535. Status: **accepted** and **built**. Owed by the owner's `doc/questions/A1865` (option 2
of `Q1865`). Follows ADRs 0910, 1902, 2244, 2667, 3957 and 4055, whose figures stay; borrows ADR
4325's counting allocator. Code: `crates/viewer-ui/examples/launch_heap.rs`,
`crates/viewer-ui/tests/launch_sequence/mod.rs`, `crates/viewer-ui/tests/launch_path.rs`
(`heap_peak`, `run_child`). Check file: `doc/checks/launch-path.toml`, every row's `open_heap_mib`
and `peak_heap_mib`. Cites no clause.

## 1. What the resident figure could not say

`open_anon_mib` and `peak_anon_mib` are anonymous high-water marks: pages the C library's allocator
asked the kernel for and the program touched. Round 2518 made the parser share dictionaries and
arrays; the open's live heap fell (dhat: 1.30 MB against 1.48), and `Well-Tagged`'s `open_anon_mib`
rose from 0.812 to 0.941 MiB, because glibc's per-thread arena keeps freed pages resident. With
`glibc.malloc.arena_max=1` the two trees swapped places. A figure one allocator setting reverses is
measuring the allocator, and a band on it can fail a change that keeps less.

## 2. The decision

- **Two new figures per row, banded**: `open_heap_mib`, the most bytes the open holds allocated at
  once, and `peak_heap_mib`, the most the open and page one hold at once beyond the device. Each is
  the bytes asked of `GlobalAlloc` less the bytes freed, from the moment counting starts, at their
  most (`tools/conformance/test-support/counting_allocator.rs`, with a ceiling that refuses nothing).
  `open` counts from just before `quorra.rs`'s open; `first-page` brings the device up, then counts,
  then opens and interprets on a thread of their own, draws page one at the gate's viewport and joins
  the preparation — the memory child's order (ADR 3957), whose device is subtracted the same way.
- **In a program of its own, `examples/launch_heap.rs`, and not in the gate's binary** (section 3).
  It runs the gate's own sequence, `tests/launch_sequence/mod.rs`, which both include by `#[path]`,
  so the two cannot drift; the gate spawns it through `run_child` with the same pinning, pool and
  environment as its own children, five times for each figure, and bands the median.
- **The resident figures stay, as the coarser report.** `peak_anon_mib` keeps its band: it is the only
  figure that sees what the heap count does not (section 4), and its half-mebibyte rounding is
  already coarse. `open_anon_mib` keeps its band too, unmoved, so that this change retakes nothing it
  did not introduce; its row comments now say the heap figure is the one that answers what the open
  holds, and a later rise of `open_anon_mib` with `open_heap_mib` still is the arena, which this
  ADR is the record of and the owner's A1865 the authority for retaking.
- **The bands** are the file's allocation rule over five gate runs — the observed range widened by a
  tenth of the value on each side — rounded outwards to a hundredth of a mebibyte rather than ADR
  4055's tenth (section 5). Each band's comment names this ADR.

## 3. What the count costs, measured first

The first build installed the allocator in the gate's binary, counting only in its memory children.
Its idle path is one relaxed load and a branch per allocation and per free, and the gate's
instruction counts are of the binary's own object, where the allocator's wrapper is. On the same
tree, the launch walk read `open_kinstructions` and `frame_kinstructions` 2.5% to 3.7% higher —
`PDF20_AN001-BPC` 1934.7 → 1982.7 thousand, `opt_demo` 319.6 → 331.3 — and seven figures left their
bands with the program unchanged. The warm open's clock showed nothing (twelve interleaved children
of each build per document, medians within each other's spread at a load of 67). A figure that moves
because the instrument beside it was installed is the instrument's regression, so the allocator went
to a program of its own, and the gate's binary is the binary it was.

## 4. What the heap figure does not see

The device's allocations in the C library — Mesa's, the Vulkan loader's, `libLLVM`'s — never reach
`GlobalAlloc`, and neither does memory the device maps, nor thread stacks, nor what the allocator
keeps resident after a free. `peak_anon_mib` still holds those, beyond the device's bring-up, and
`bring_up_anon_mib` prints the bring-up's own share; both are unchanged.

## 5. The retake

Five runs of the gate's counted half on 2026-12-05, each figure the median of five children:

| row | `open_heap_mib` | band | `peak_heap_mib` | band |
|---|---|---|---|---|
| AN001-BPC | 0.215 | 0.19 .. 0.24 | 16.492 .. 16.515 | 14.84 .. 18.17 |
| WTPDF | 0.871 | 0.78 .. 0.96 | 18.439 .. 18.446 | 16.59 .. 20.30 |
| ISO 32000-2 | 4.891 | 4.40 .. 5.39 | 23.654 .. 23.937 | 21.28 .. 26.34 |
| bug1815476 | 0.144 | 0.12 .. 0.16 | 37.042 .. 37.060 | 33.33 .. 40.77 |
| xfa_filled | 0.068 | 0.06 .. 0.08 | 12.747 .. 12.759 | 11.47 .. 14.04 |
| opt_demo | 0.076 | 0.06 .. 0.09 | 15.493 .. 15.502 | 13.94 .. 17.06 |

The open's count was the same to the byte in all twenty-five children of every row. Page one's
moved by at most 1.2% (ISO 32000-2), which is rayon and the device's threads ordering their
allocations; an unpinned child, whose pool is the machine's, read 16.15 to 17.13 MiB on the first
row, which is the headroom the tenth keeps. Rounded to a tenth of a mebibyte, as ADR 4055 rounds the
resident open, the three smallest opens would read 0.0 .. 0.1 or 0.1 .. 0.2, a band four times its
figure; a hundredth keeps the rule's tenth.

`peak_heap_mib` reads above `peak_anon_mib` on most rows, three times it on the first: the count
is every byte asked for, and a byte asked for is resident only once touched and only where the allocator found no page it already had —
the bring-up's freed pages are reused, and the frame's buffers are touched as they are drawn. The two
are different quantities, which is the point of keeping both.

## 6. What it costs

Ten more children per row: five opens and five first pages, each first page a device bring-up under
the code's GPU lock. The bands are tight because the count is exact: it moves only where the program's
allocations do, and where rayon's scheduling reorders them.
