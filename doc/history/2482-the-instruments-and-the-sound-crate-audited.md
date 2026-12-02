# 2482 — The instruments and the sound crate audited

2026-12-02, worktree `pdf-viewer-audit`, on main at `f39da5848`. This was a read-only audit of
`gate-ratchet`, `raster-compare`, `test-scenes`, `quorra-draw` and `quorra-sound`, read as a round
that must trust their verdicts would.

The review is `doc/reviews/2482-instruments-and-sound-audit.md`. Its findings are in
`doc/reviews/2482-instruments-and-sound-audit/findings.json`: `2482-I01` to `I09`, 2 medium and
7 low.

- **I01.** `quorra-draw` drops `Interpretation::unsupported`, so an incomplete page exits 0 and is
  not reported.
- **I02.** `quorra-draw`'s test passes when no device comes up (ADR 0004).
- **I03.** The helper-program test passes on both outcomes and uses no stand-in device.
- **I04, I05.** In SSIM, black on transparent equals nothing. A short raster panics, and a missing
  map entry counts as similar.
- **I06.** The sampled scene's error bound is twice the true one and placed at the inflections. The
  test still fires; this was modelled, not run.
- **I07.** The headroom ratchets accept an empty reason.
- **I08, I09.** Wrong quadrant labels, and the CMYK-table dependence is not stated.

What holds:

- The ratchets fail on an empty walk.
- Size mismatches are caught before any swallowed `Err`.
- No scene value comes from another renderer.
- `quorra-draw` holds the lock for exactly the device's life.
- Every sound is decoded in the media worker, with the helper's wire bounded.

The earlier findings (2346-Q09, 2338-V07, 2314-T10, 2389-S01 to S07, 2364-D05/D12, 2479) were not
filed again. One Sonnet subagent took the census of `test-scenes`' users, and its flags were
re-checked before filing.

Nothing was fixed, and no question was asked.

Ledger: no row moves; no code changed.

**Gates.** None ran. The brief forbids every `cargo` command in this round, and the round changed no
code: it added one review, its findings file and this record. No gate ran (0 of 0).
