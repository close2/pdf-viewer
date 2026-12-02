# 2466 — The confinement boundaries audited since review 2385

2026-12-02, worktree `pdf-viewer-audit`, on main at `a1771fc78`. This was a read-only audit of what
changed at the process boundaries in `viewer-confined`, `confined-transport`, `pdf-sandbox`,
`pdf-media-worker` and `pdf-script-worker` since `1e2629d15`. Round 2462's `Shared` store was read
from its committed branch. Review: `doc/reviews/2466-confinement-boundaries-audit.md`, with
findings `2466-B01` to `B07` (1 high, 3 medium, 3 low).

- **B01 (high).** The confined viewer's read-ahead thread interprets the next page with the face
  port armed. A font the page does not embed sends a `RESOURCE_REQUEST` while the host waits on no
  answer. The thread then reads the socket beside the serve loop, so the next command's bytes go to
  whichever thread wins. This is record 2458's trap in the read ahead, which ADR 4244 judged by the
  progress channel alone.
- **B02.** The decoder and interpreter profiles admit executable mappings, and both now run
  `zune-jpeg`'s `unsafe`.
- **B03.** Event strings reach `quorra-confined`'s terminal unescaped.
- **B04.** On 2462's branch, a worker can fill a fingerprint bucket of the store.
- **B05 to B07.** The JPEG answer is not held to its request. A `DNL` frame is walked in the parent.
  The build stamp does not cover the script and face-request wires.

Nothing was fixed. No owner question was asked.

Ledger: no row moves; no code changed.

**Gates.** None ran. The brief forbids every `cargo` command in this round, and the round changed
no code: it added one review, its findings file and this record. No gate ran (0 of 0).
