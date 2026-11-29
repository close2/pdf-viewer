# 2388 — Today's fix rounds verified, second half

A read-only audit of main at `14e5d9775`, worked in the worktree `pdf-viewer-audit4`. It built
nothing and fixed nothing. It verified rounds 2351 to 2360, 2362 and 2376. For each it read the
diff against the round's record, its ADRs, and the findings or owner answers it built. The review
is `doc/reviews/2388-fix-verification-second-half-audit.md`, and the findings are in
`doc/reviews/2388-fix-verification-second-half-audit/findings.json`: 21 findings, 1 high,
10 medium and 10 low.

- **Hold:** 2351, 2352, 2355 and 2362. 2354 and 2358 hold apart from low findings.
- **Y19 (high).** Round 2353's H02 reaches only the core's warnings. The host's warn-level
  sentences for embedded documents, remote documents, media, submissions and launches still go
  to a status line that `/HideWindowUI` hides.
- **Owner answers built short:** A1156 (Y13: `ask` and `warn` lift a read-only annotation's
  press silently), A1171 (Y10: the real-time rule set has no host), A1176 (Y06: the
  content-stream value limits are not photographed) and A1177 (Y05: five of L06's losses still
  go unstated).
- **Other mediums:** Y01 GoToE root asked as an import. Y02 signed-revision view changed by
  actions. Y09 freshness applied to the whole path. Y11 a listed signer is valid with no
  validity check. Y14 a script still cannot switch a lock the reader can. Y16 split carries
  `/XFA` with pruned values.

Four fresh subagents each read three rounds. Their medium and high findings were checked against
the code at HEAD before filing, and one Sonnet subagent assembled the JSON. One owner question
was written, Q1376 (does `ask` cover a press on a read-only annotation).

**Gates.** The brief made this round read-only, with no `cargo` command of any kind, because disk
is the machine's limit and the lane has no build directory. The round changed documentation only.
No gate ran (0 of 0).
