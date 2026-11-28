# 2321 — The teaching walks audited against the code they teach

A read-only round on main at `30e5cb712`, built nothing. It followed each of the six walks under
`doc/teaching/` stage by stage against the code and `doc/md/`: names, claims of behaviour, clauses
and quotations, and what a student would miss. The review is
`doc/reviews/2321-teaching-audit.md`, and its findings are in
`doc/reviews/2321-teaching-audit/findings.json`: 59 findings, 5 high, 17 medium and 37 low.

- **Names hold, sentences do not.** Every `Type::member` pair (108) and the paths and identifiers
  the passes looked up resolve; five sentences teach the opposite of the code: the page walk's
  whole-file read (W01), off-layer text left out of the text layer (W02), the glyph walk's width
  order (W03), TS 119 172-3/-2 policies "refused" (W04), RFC 0014 "to come" (W05).
- **Omissions** a student would miss: the save asked of the restriction policy (W14), the windows
  drawing on the device (W10), trusted lists as anchors (W08), the provisional readback (W21).
- **The gate** holds names and cannot hold a sentence; nothing makes a walk's re-read happen, and
  the files the walks depend on took 52 to 118 commits each since their walk was edited (W57). A
  per-walk stamp of those files' hashes is proposed. Quotations in walks are checked by nothing
  (W58); `Type::member` pairs are never looked up (W59).
- Two walks proposed: how a document is opened, and how the confined workers are fed.

2312-A07 (the `/SigFlags` gate) was not re-filed and has not been fixed. Each walk had one Sonnet
pass; the round re-read the high findings and most mediums in the code before writing them. No
owner question was needed.

**Gates.** None ran. The brief made this round read-only, with no `cargo` command of any kind,
because disk is the machine's limit and the lane has no build directory; the round changed
documentation only. No gate ran (0 of 0).
