# 4055 — What an open allocates is taken beyond what its child held before the open

Session 2404. Status: **accepted** and **built**. Follows ADR 2244, whose figure this corrects, and
ADRs 2667 and 3957, whose construction it borrows. Context: rounds 2371 and 2381, whose launch
gates read `PDF20_AN001-BPC.pdf`'s `open_anon_mib` at 1.004 against 0.5 .. 1.0 with the open
unchanged. Code: `crates/viewer-ui/tests/launch_path.rs` (`phase_open`, `open_allocation_mib`,
`anonymous_resident_kib`). Check file: `doc/checks/launch-path.toml`, every row's `open_anon_mib`.
Cites no clause.

## 1. What the figure carried

ADR 2244 made the figure the open child's `VmHWM` less its file-backed resident pages. What is
left is every anonymous page, and that includes the pages the dynamic loader wrote before `main`:
the binary is position-independent, so its writable segment (`.data.rel.ro`, 412 KB in this
binary, and `.data`) is relocated at load, and each page a relocation writes becomes a private,
anonymous page of the binary's own mapping. How many there are follows that segment's size and
where it falls against a page boundary, and code anywhere in the workspace moves both.

**Reproduced** by running the gate's own open child (the test binary with
`PDFVIEWER_LAUNCH_PHASE=open+small-pages`, `--exact launch_probe`) of several builds of the gate
binary, interleaved, and computing both figures from the one line each child prints. Three builds of one tree,
differing only in a `#[used]` static appended to `launch_path.rs`: none; 2048 bytes of `.rodata`,
which moved the writable segment 1920 bytes so that `.data` spans three pages rather than two
(round 2381's layout); and `[&str; 4096]`, 64 KiB of relocated `.data.rel.ro`. Twelve children of
each on each of the six rows, in MiB:

| row | old figure, no pad | old, 64 KiB pad | new figure, both builds |
|---|---|---|---|
| AN001-BPC | 0.988 .. 0.992 | 1.051 .. 1.055 | 0.324 |
| WTPDF | 1.477 .. 1.481 | 1.543 | 0.813 |
| ISO 32000-2 | 3.633 .. 3.637 | 3.695 .. 3.699 | 2.969 |
| bug1815476 | 0.934 | 0.992 .. 0.996 | 0.266 |
| xfa_filled | 0.785 | 0.844 .. 0.848 | 0.117 |
| opt_demo | 0.781 | 0.840 .. 0.844 | 0.113 |

The 64 KiB static took the old figure past AN001-BPC's ceiling with nothing in the open changed.
The `.rodata` pad moved neither figure here (one child of four read one page less, before and
after alike): which boundary a shift crosses is layout luck, which is the point.

## 2. The decision

- The open child reads its anonymous pages (`Anonymous:` of `/proc/self/smaps_rollup`) just
  before the open, before its read counters, since reading `/proc` is itself a read. The row's
  figure is the anonymous high-water as before, less that reading: what the open added on top of
  the loader's, the C library's and the harness's own pages. Every row's figure in both builds is
  the same to the kibibyte across all twelve children.
- **The rollup, and not `VmHWM` less the file-backed pages, for the reading before.** The kernel
  keeps the resident total in per-processor counters and `VmHWM` reads them as they stand; read
  that way, the figure before the open moved by 64 KiB over three children whose high-water read
  the same. The rollup's, which walks the page tables, moved by one page in 18 of 144 children,
  and in each of them the high-water moved by the same page, so the figure did not.
- **`peak_anon_mib` carries no such term, by construction**: each memory child's figure is its
  high-water less what it had allocated once its device was up (ADRs 2667, 3957), and the
  loader's pages are written before either reading. The nine children's noise (about half a
  mebibyte) is far above the term, so nothing there was changed.
- **The quantity changed, so the bands are restated, and the A/B above is why.** Each is this
  file's allocation rule, the observed figure widened by a tenth of itself on each side, rounded
  outwards to **a tenth of a mebibyte rather than half**. The half mebibyte was one huge page's
  headroom; this child's huge pages are off and its figure does not vary at all, and rounded to a
  half the three smallest rows would read 0.0 .. 0.5, a floor that no longer catches a harness
  measuring nothing, which is what the owner's `A32` kept the two-sided band for.
- ADR 2244's plant still reads: a mebibyte held live across the open is in the high-water and not
  in the reading before it, so it adds a mebibyte to the figure, past every ceiling.

## 3. What it costs

One read of `smaps_rollup` in the open child before its clock. The bands are narrow: the
narrowest edges are 17 KiB (xfa_filled's floor, 0.1 against 0.117) and 34 KiB (bug1815476's
ceiling, 0.3 against 0.266), so the open path allocating 34 KiB more on that row fails the gate.
That is a change in what an open allocates, which is the thing the band exists to show, and it
is read and restated by the rule rather than absorbed. The gate no longer reports what the
loader's relocation costs in memory; `size -A` of the binary does, and it is not the reader's
open.
