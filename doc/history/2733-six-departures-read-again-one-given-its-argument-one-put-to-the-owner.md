# 2733 — Six departures read again: one given its argument, one put to the owner

2026-12-10, `pdf-viewer-lane7`, `round-2733` on main `10601666c`; ADR 6069, Q2234.

- **§12.6.4.6 first** (ADR 6069). Its first sentence named no ADR, so `departures` listed nothing
  to re-read. The argument existed: ADR 1358 decided it, and the owner kept it at every level
  (A668 (2), 2026-10-27). The first sentence now names both. Four stale sentences were corrected:
  the default is `ask` (A562, ADR 2185), not `refuse`; the menu entry and
  `QUORRA_POLICY_LAUNCHED_DOCUMENTS` exist; Q562 and Q668 are answered.
- **§12.10.2**: still true, the owner's (A271). Meeting it misplaces the census's projected maps. Kept.
- **§12.7.8.3.3**: still true, ours. One cost has fallen: `pdf_transform::update`'s `InsertPages`
  writes pages by §7.5.6, but from above `pdf-model`, where `ViewState::save` cannot reach it. Kept;
  the page write, new fields and a renaming choice are unbuilt.
- **§12.2**: still true, but ADR 1145's premise fell. The menu bar no longer holds only the levels:
  ADR 4140 put the command menus there. Hiding those is cheap, but it would reverse review 2392 Q10's
  remedy whenever a document asks, so Q2234 puts it to the owner. Kept, citing Q2234.
- **§12.5.2**: still true, ours (ADR 0304; A63 gave only the word). Meeting it whole needs a face
  that covers everything a person can type, which is a stack decision. ADR 2548's owed `/DA`
  fallback is the cheaper half. Kept.
- **§12.5.6.23**: both refusals still true. A668 (3) orders the JPEG 2000 one ended, and it stops
  at 24 bits because `hayro-jpeg2000` reconstructs in `f32`. The two-input calculator is ours
  (ADR 2528). Kept. The code is `crates/pdf-transform/src/redact*`, which was round 2731's this batch.
- **Trap**: `git add -N doc/adr/x-*.md` with a glob fails on this worktree's `doc/specs` symlink.
  `git add --intent-to-add -- <path>` works. `git update-index --add --info-only` stages the
  content, not the intent.

**Gates.** `final.sh` once on the final source (stamps equal), `-p conformance`, the only crate a
doc change reaches: fmt 0; clippy 0; worker bins 0; rustdoc 0; nextest 530 of 531, conformance 100.
The one failure in both was this record before this paragraph existed
(`every_record_since_the_rule_states_its_gates`); re-run alone after it was written, 0. Audit
difference: none against an empty manifest once that test passes.

**Ledger**: six rows `departed` before and after; no code or test changed. No owner audit file
edited. **Left**: §12.5.2's `/DA` fallback (ADR 2548 section 2); Q2234's answer; §12.7.8.3.3's page
written by the save; §12.5.6.23's decoder past 24 bits.
