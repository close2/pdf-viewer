# 4416 — An empty dictionary or array allocates nothing, and the open's memory read against main

Session 2518. Status: **accepted**. Context: ADRs 4413, 4414, 2244 and 4055; `doc/checks/launch-path.toml`'s
`open_anon_mib`; `CLAUDE.md` principle 2.

**The decision.** `Dictionary` holds `Option<Arc<BTreeMap<Name, Object>>>`, `None` exactly when it
is empty: `insert` makes the map on the first entry, `remove` drops it with the last, and readers see
one compile-time empty map. Equality and `Debug` read the map, so an emptied dictionary equals and
renders as a new one (`a_dictionary_emptied_by_removal_is_the_empty_dictionary`). A parsed `[]`
shares one empty `Arc<[Object]>`. So C1's extra allocation is paid only by a container with entries.

**Why it was asked.** The launch walk read `Well-Tagged-PDF-WTPDF-1.0.pdf`'s `open_anon_mib` at
0.945 MiB against its band of 0.7 .. 0.9; main reads 0.81 (round 2517's walk of main, which holds
ADR 4395's walk). It is the one launch figure C1 moves the wrong way.

**What was measured, with the walk's own child.** `launch_path`'s test binary, built in release
from main (`d5cb54fe7`) and from this tree, run as the walk runs its child (`--exact launch_probe`,
phase `open+small-pages`, the calibration document set), three runs each; the figure is the child's
anonymous high-water less what it held before the open, as `open_allocation_mib` reads it:

| tree | `Well-Tagged` open |
|---|---|
| main | 0.812 MiB, as the walk |
| this tree, arrays `Arc<[Object]>`, empty containers unallocated | 0.941 MiB |
| arrays `Arc<Vec<Object>>`, shrunk to fit | 0.977 MiB |
| arrays `Arc<Vec<Object>>`, not shrunk (no copy at the parse) | 1.039 MiB |

The other five documents read at or below main in every variant. Under the same child:

- **Live heap is lower, not higher.** dhat's maximum of live bytes is main's open at 1 476 012 bytes
  in 2 604 blocks; this tree's maximum, 1 296 202 bytes, falls in the calibration pass after the
  open, so its open holds less. Massif with `--peak-inaccuracy=0` agrees, and over the whole child
  this tree allocates 119.7 MB in 331 154 blocks against main's 136.9 MB in 342 098.
- **The difference is where glibc's allocator leaves pages resident.** The open runs on the test
  harness's thread, so in a thread arena. With `glibc.malloc.arena_max=1` the figures reverse: main
  1.160 MiB, this tree 0.934. A fixed `glibc.malloc.mmap_threshold` changes neither.
- **The suspects the per-object arithmetic named are not it.** Per dictionary the `Arc` costs one
  48-byte chunk, and the map's leaf node is 88 bytes smaller with a 24-byte `Object` (32 before).
  Removing the copy a parsed array makes into its `Arc` (arrays as `Arc<Vec<Object>>`) raised the
  figure instead, so the variant stays `Arc<[Object]>` as ADR 4414 has it.

**The owner's answer, and the band it moves.** `doc/questions/A1865` accepts C1 with this figure:
the `Well-Tagged` open band is retaken once, by `doc/checks/launch-path.toml`'s allocation rule with
ADR 4055's rounding to a tenth, over twelve children of the walk's own `open+small-pages` child on
the merged tree (main `98c538fe7` with this change): 0.941 MiB in all twelve, so 0.8 .. 1.1, where it
was 0.7 .. 0.9 around 0.813. The breakdown above is the reason written beside it: the open's live heap
fell, and the resident high-water rose by what glibc's per-thread arena keeps resident. The eleven
counted instruction figures that fell below their bands are retaken downward by the file's rule in
the same change. A1865's second option — banding the open on the counting allocator's live-heap
peak, with the resident figure kept beside it unbanded — is a later round's.
