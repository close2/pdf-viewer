# 2385 — The confined process protocols audited

A read-only round on main at `795f3ddc6`. I worked in the worktree `pdf-viewer-audit5`. It built
nothing and fixed nothing. It read `confined-transport` (frames, greeting, supervision, the host's
read loop, streams), `viewer-confined`'s protocol and its host in `quorra-confined`, and, through
two Sonnet census subagents, `pdf-vfs`'s, `pdf-transform`'s, `pdf-sandbox`'s, `pdf-media-worker`'s
and `pdf-script-worker`'s host-side decoders. A third subagent compared each greeting's magic with
the wire changes made after it was set. The review is
`doc/reviews/2385-confined-protocols-audit.md`, and its findings are in
`doc/reviews/2385-confined-protocols-audit/findings.json`: 11 findings, 1 high, 5 medium and 5 low.

- **W01.** `quorra-confined` writes an unsolicited `Event::Saved` to disk, unchecked against
  §7.5.6's prefix rule that `pdf-vfs` already enforces.
- **W02, W03, W07.** Worker and script text reaches the terminal and title unescaped.
- **W04.** `pdf-vfs` image names from the worker are not checked.
- **W05.** Three magics did not move through wire changes, and only `pdf-sandbox` has a build stamp.
- **W06.** Transform sink opens are uncounted.
- **W08 to W11.** Codec strictness, unnamed reply mismatches, adopted counters, two spliced doc
  comments.

Held: allocation before bound, unknown kinds, descriptor direction, death never read as success,
the desynchronising header error always followed by dropping the worker, and host-side policy for
links, remote documents, submissions and media. No owner question was needed.

**Gates.** The brief made this round read-only, with no `cargo` command of any kind, because disk
is the machine's limit and the lane has no build directory. The round changed documentation only.
No gate ran (0 of 0).
