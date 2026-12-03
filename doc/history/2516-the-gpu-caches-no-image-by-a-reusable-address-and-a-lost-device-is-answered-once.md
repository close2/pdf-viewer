# 2516 — The GPU caches no image under another's grid, and a lost device is answered once

2026-12-03, worked in the worktree `pdf-viewer-lane5`, on main at `a10b081a7`. The round fixed six
GPU findings of reviews 2475 and 2479, correctness first, each from a test that failed on main.

- R03 (ADR 4401): `render-raster`'s image key is the samples' address, the grid and the factors —
  every field of the upload. On main a 2 × 3 and a 3 × 2 image over one buffer drew the second
  from the first's texture (`tests/image_grid_key.rs`). The pin already keeps the address unique.
- K03 (ADR 4402): the window renderer keeps wgpu's device-lost account; `Kept::Device` answers every
  frame; neither device nor processor is asked after it, and the window stops asking. On main a
  destroyed device was tried every frame and reported as a readback that did not map. The test ran
  once on the RX 580 under `tools/hang-capture.sh` before and after: no kernel entry.
- K04 (ADR 4403): a lost surface is `Refused` in words in both hosts, not `AskAgain` for ever.
- K06 (ADR 4404): `evaluate_soft_masks` asks the group-blit bound before the first mask render.
- K05 (ADR 4405): `render_checked` refuses a scene whose images pass vello's 8192² atlas, by name
  (`GpuRasterError::ImageAtlas`); `vello_encoding` is a direct dependency to read the scene's image
  patches. Planted off, the 9000 × 16 image came back with all 144 000 pixels the medium's white.
- R02 (ADR 4406): raster carries a retained encode across a release that touched no id its scene
  names (`Scene::resources`, `RetainedScene::carry_over_releases`). Planted off, the page under an
  alternating chrome was encoded again from the fourth frame on; with it, every frame replays.
  raster's `function_retained` test that pinned the old answer now states the new one.

Left: a lost device and a lost surface are said, not rebuilt (both need the window handle); the
atlas check is what no packing can beat, not vello's packing itself; N masks held at once are not
counted against the target.

**Trap.** Planting a line off with `sed`, building, and restoring it left `sccache` serving the
planted `raster-gpu` for the restored source: the test failed with the fix in place and passed
with any added line. `RUSTC_WRAPPER=` rebuilt it right; every later debug build ran without it.

No ledger row changed status; §8.9.5.1's row names the new test.

**Gates.** fmt 0; clippy `-- -D warnings --all-targets` over the six crates and their six reverse
dependents 0; workers built 0; nextest `--lib --bins --tests` of the twelve 1512 of 1513 passed
(exit 100: raster's pin of the old release answer, then changed and passing, 11 of 11); the manifest
expects none; rustdoc 0; `fuzz` check 0; conformance 506 of 507 (this paragraph, now written).
The turn walk ran under a load of 30 to 161 against 32 and judged none of 8 pages; it and the
launch walk, still queued for the lock, were stopped, and both are owed on a quiet machine.
