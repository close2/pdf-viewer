# 2760 — A path's edges bounded in the aliased converter

Lane 7, bottom-up from round 2755's survey of both corpus caches. ADR 6285.

**The finding, re-verified on this base.** Three first pages never finished in `render_cpu::scan::aliased`:
`PDFBOX-4778-0.pdf` and `GHOSTSCRIPT-695040-0.zip-51.pdf` aborted on 3 199 706 080 bytes of `Edge`s, and
`GHOSTSCRIPT-695040-0.zip-37.pdf` ran past 150 s. Each is one stroke past the measured range whose outline's joins
and caps are curves millions of pixels across: `MOST_CHORDS` bounded one curve and nothing bounded a path.

**The change.** A path's edges on the page's grid are counted from its segments before one is built, and a path
stating more than `MOST_EDGES` (2^22, 160 MiB of `Edge`s) is refused by name, `CpuRasterError::PathEdges`; the
`Result` is carried from `scan::fill_as` and `scan::mask_fill` to the command, and `safedocs survey` says the
refusal. The refusal is the draw's, as the composited bound's is (ADR 5405): a page without the mark would be a
plausible wrong image (trap 5). Three tests in `render-cpu/tests/all/aliased_past_the_range.rs`; the fill and the
clip past the bound failed first (both drew 4.2 M edges and returned a raster).

**Before and after** (release `safedocs survey`, one thread, 1.9 GiB data limit): `PDFBOX-4778-0.pdf` abort, 8.7 s,
1 786 MiB → refused (60 933 384 edges), 4.2 s, 289 MiB; `…zip-51.pdf` abort, 18.4 s → refused, 5.5 s, 290 MiB;
`…zip-37.pdf` killed at 150 s, 766 MiB → refused (6 530 705 edges), 2.3 s, 124 MiB.

**The graphics device's lane**, read and not run: raster-gpu's processor flattening caps one cubic at a depth of 16
and bounds no path (`Coverage::Cpu`, `winds_two_values`); its device route prices edges before the buffer.
`lane_diff` unwraps the oracle, so it could not show the lanes on the witness. Bounding them is the next round's.

**Not reached**, handed over with what was learnt: the compositing hangs `GHOSTSCRIPT-688696-0.pdf` and
`-692627-0.pdf` (both past 150 s on this base; the first's profile is diffuse, 17.7% under
`pdf_sandbox::clock::processor_time`'s reads of `/proc`); `GHOSTSCRIPT-695916-0.pdf` at 66.9 s; six allocations.

**Premises.** Held: the abort and the hang are `flatten`'s (the backtrace and the refusal's counts). The brief's
`tools/round.sh code` has no such kind; `pixels` was read. The sibling line naming `render-cpu/src/scan/` for
round 2732 was stale: no worktree held it, and this round's brief owns it.

**Teaching.** `how-a-page-lands-on-the-screen.md` Stage 5 and The whole walk, `how-a-glyph-reaches-the-screen.md`
Stage 5 and The whole walk re-read whole against the files as they stand; nothing they state had changed; stamped.

**Gates.** `final.sh` (`-p render-cpu -p safedocs`, the fuzz check because `CpuRasterError` gained a variant, and
the audit difference): fmt 0, clippy 0, bins 0, nextest 0 (330 of 330), rustdoc 0, fuzz 0, audit difference 0
(failed 0, expected 0), stamps equal; conformance 100 on the four teaching stages only, which were re-read and
stamped after it; `cargo nextest run -p conformance` alone after this record: 537 of 537. Ledger: §10.7.4
`departed` before and after.
