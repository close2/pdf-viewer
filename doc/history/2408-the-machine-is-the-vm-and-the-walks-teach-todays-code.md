# 2408 — The machine is the VM, and the walks teach today's code

Round 2408, a documentation round in the worktree `pdf-viewer-lane4`, on main at `b9a0ef47e`. No
code changed; no ADR and no question were needed.

- **A1296** (the owner's licence to edit `CLAUDE.md`): the *GPU* paragraph names the ticket queue
  in `/run/lock/gpu.queue` beside the `flock`, which both `with-gpu-lock` and `gpu_lock.rs` join
  (ADR 3093); the *Processor and memory* paragraph says the slice is `Delegate=no` with the
  delegation the user manager's, a hard `memory.max` with no `memory.high`, swap allowed into a
  zram device, and names the `systemctl show`, `/proc/swaps` and zram commands that read each,
  measured on 2026-11-30 rather than copied. `doc/environment.md`'s machine section is the VM's
  (Debian, RX 580, user `quorra`, no owner session, no owner's loop, one class of core, the
  `sccache` wrapper on `PATH`); `doc/PLAN.md` §7 names `dpkg`, `mesa-vulkan-drivers` and
  Debian's KDE packages. Not touched, as A1296 names only two paragraphs: `CLAUDE.md`'s
  introduction still says `doc/environment.md` describes the notebook.
- **Review 2398's highs**: T01 (a saved appearance is a new object, ADRs 3953, 3954), T02 (two
  restriction questions, the stricter wins, the flag lifted below `on`, ADR 4007), T03 (the policy
  tree and name constraints, ADR 2724), T04 (the trust conditions over the policy's own trust
  points, ADRs 2714, 2720, 2787). The signature walk also states ADRs 4058, 4059 and 4063.
- **Also closed**: 2398's T05, T06, T10, T11, T12, T13, T15, T16, T17, T18, T19; 2321's W01, W03
  and W05 (the page walk's open, the glyph walk's width sources, the PDF/A walk's RFC 0014).
- **Left**, in 2398's order: 2321's W02 (its test first, the code may be wrong), T07, T08, T09,
  T14 (a fixture per walk), T20 to T30, and 2321's other open findings per walk.

**Gates.** No crate's source changed, so fmt, clippy, nextest, rustdoc and the fuzz check are not
owed. `cargo test -p conformance --test teaching` exit 0, 3 passed; `cargo test -p conformance
--no-fail-fast` exit 0, 487 passed, over the final tree.
