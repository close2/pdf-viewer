# 5946 — A type only PDF 2.0 defines is mapped at part 2 only as somebody stated

Session 2717. Status: **accepted**.
Context: ISO 19005-2 section 6.7.3.4; ISO 32000-2 Annex M and 14.8.2.2; ISO/TS 32005 clause 5;
ADR 5857 (the row at part 2), ADR 4814 (the namespace's own map carried), ADR 1990 section 6.

## Context

ADR 5857 made the nine types Annex M lists as PDF 2.0's alone non-standard at part 2, and noted
that `Artifact` has no ISO 32000-1 counterpart.

## Decision

The converter maps such a type only as the producer (`/RoleMapNS`, ADR 4814) or the operator
(`role-map`, ADR 1990) stated; otherwise the row stays refused with `ROLE_MAP_NEEDS_A_JUDGEMENT`.
Neither Annex M (informative, a list) nor ISO/TS 32005 (coexistence in a PDF 2.0 file) states a
mapping, so a default would be a judgement about what the producer meant — and for `Artifact`, a
claim that content its producer called not-real is real. Whether to carry one is asked as
`doc/questions/Q2218`.

## Consequences

- Test: `a_type_only_pdf_two_defines_and_nobody_mapped_stays_refused_at_part_two`, a pin (it passed
  when written); no output, so nothing for a second judge.
- Reopened by Q2218's answer.
