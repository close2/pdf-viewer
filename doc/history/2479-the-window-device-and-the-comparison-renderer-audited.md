# 2479 — The window's device and the comparison renderer audited

2026-12-02, worktree `pdf-viewer-audit`, on main at `6bbeafd68`. A read-only audit of
`viewer-device`, the window's device on a thread of its own, and of `render-gpu`, vello's backend
kept as the cross-backend comparison. It checked the lock held from bring-up to drop, the
swapchain's states, the lane choice, launch-path work, threads and their joins, and the budgets a
page can drive.

Review: `doc/reviews/2479-window-device-and-comparison-renderer-audit.md`, with its findings in
`doc/reviews/2479-window-device-and-comparison-renderer-audit/findings.json` (`2479-K01` to
`K14`: 6 medium, 8 low).

- **K01.** 2475-R01 extended to the owners it did not name: `Window::partial`, `Link`'s
  uncollected `done` channel, and the thread closure's channels each free device memory after the
  device's section ends.
- **K02.** Five `render-raster` cross-backend tests drop the vello device's `Hold` when their
  `backends()` helper returns. In `singular_transform`, where raster has no device, vello runs with
  no lock at all.
- **K03, K04.** A lost device is asked again on every frame and is never replaced. A lost surface
  is answered "ask again", and the host does so every tick, saying nothing.
- **K05, K06.** Vello drops any image, a soft mask included, that its 8192² atlas cannot hold, and
  `render_checked` does not see it. Soft masks are rendered before the group budget is asked.
- **K07 to K14.** No uncaptured-error handler in `render-gpu`. A close does not interrupt a
  processor draw. A refused thread spawn is silent. An over-limit sharp pass is reported at the
  next present. Six device tests pass by skipping. A fresh pair is allocated per look. The crate
  docs are stale. ADR 0004's byte-identity claim has never been checked on this card.

The review answers whether `render-gpu` may have the scripted RX 580 run. It may, with K02's five
files fixed or left out and the run under the hang capture. About 4,500 of 12,000
`viewer-device` lines and 1,400 of 3,100 `render-gpu` lines were read directly. The review lists
the ranges. No subagent was used.

Nothing was fixed. No owner question was asked.

Ledger: no row moves; no code changed.

**Gates.** None ran. The brief forbids every `cargo` command in this round, and the round changed
no code: it added one review, its findings file and this record. No gate ran (0 of 0).
