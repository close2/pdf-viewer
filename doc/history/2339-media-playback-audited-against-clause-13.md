# 2339 — Media playback audited against clause 13 and RFC 0015

A read-only round on main at `32d903836` that built nothing; worked in the worktree
`pdf-viewer-audit5`. It audited rendition selection, the play parameters, the media worker's
confinement and wire, the MP4 reader's bounds, H.264's output order and the interlaced hand-off,
and the media level and hand-off against ISO 32000-2 §13.2 and §13.3, RFC 0015, ADRs 1960 and 3526,
and A946 and A1006. The review is `doc/reviews/2339-media-audit.md`, and its findings are in
`doc/reviews/2339-media-audit/findings.json`: 8 findings, none high, 4 medium and 4 low.

- **U01.** An interlaced clip is said to be handed on, and nothing hands it on.
- **U02.** Own-player viability is decided by `/CT` alone. A coding the worker refuses is neither
  handed on nor passed over for the selector's next rendition.
- **U03.** An unlisted-type clip is written with no ending and opened by content, and only seven
  magic prefixes are screened.
- **U04.** A form XObject clip is refused on a decayed exclusion. Question Q1240 is open.
- **U05 to U08.** `/P`'s stale premise and the 13.2.3 ledger notes; no host place for Table 279's
  preferences; control characters in worker sentences; H.264 output order and the fixed hold.
- **What holds.** No document byte is decoded unconfined in the host. The MP4 bounds are counted.
  The MH and BE rules and `/TF` are read as the clause says. `ask` is the default.

Reviews 2307 to 2336 were checked for overlap, and nothing was filed twice.

**Gates.** The brief made this round read-only, with no `cargo` command of any kind, because disk
is the machine's limit and the lane has no build directory. The round changed documentation only.
No gate ran (0 of 0).
