# 2389 — Sound and the audio worker audited

A read-only round on main at `14e5d9775`. I worked in the worktree `pdf-viewer-audit5`. It built
nothing and fixed nothing. It compared ISO 32000-2 §13.3's Table 305, §12.6.4.9's Table 212 and
Table 291's play parameters with four parts of the code: `pdf-media-worker`'s sample decoder and its
WAVE and AAC halves, `pdf-model`'s hand-off WAVE writer, `viewer-host`'s player, and the sound helper
`quorra-sound`. The review is `doc/reviews/2389-sound-audit.md`, and its findings are in
`doc/reviews/2389-sound-audit/findings.json`: 7 findings, 3 medium and 4 low.

- **S01.** Sounds past about 175 s at 48 kHz stereo are refused. The bound counts the whole clip
  before the section is cut, and its comment says six minutes.
- **S02, S03.** A helper that dies is never replaced. A device lost mid-pass never ends the sound
  for the window.
- **S04.** The helper is unconfined. Its justification overstates what crosses to it.
- **S05.** `/Mix` true has been deferred with no todo.
- **S06.** Two ledger notes still say the playing is excluded.
- **S07.** A refused first AAC unit shifts the timeline.

What held: every Table 305 encoding, with µ-law and A-law checked against G.711's expansions, the
big-endian bit packing, the hand-off WAVE's re-biasing, the frame-aligned runs, the stated
conversion choices, `/V`, `/RC` and duration, and the `ask` default. The brief's premise that the
helper "may open the sound device only" did not hold (S04). No owner question was needed.

**Gates.** The brief made this round read-only, with no `cargo` command of any kind, because disk
is the machine's limit and the lane has no build directory. The round changed documentation only.
No gate ran (0 of 0).
