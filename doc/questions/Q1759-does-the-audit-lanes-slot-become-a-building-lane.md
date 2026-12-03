# Q1759 — Does the audit lane's slot become a building lane now that everything is audited?

Source: the owner's request of 2026-12-02 for "one audit lane (unless everything has already been
audited)", and reviews 2466 to 2501.
Status: **open** — answered when `A1759-does-the-audit-lanes-slot-become-a-building-lane.md` exists beside this file.

## Why it needs the owner

The audit lane ran rounds 2466 to 2501. Together they cover:

- every crate changed since the 2395–2398 audits;
- the ledger rows changed since the clause-by-clause pass;
- the crates whose last audit was oldest;
- a hostile-input reading of every layer: syntax, content, fonts, images, colour, annotations and
  forms, the document structures, signatures, transform and archive, and the host's own inputs.

Every area the request named is now audited, so by the request's own condition the lane has nothing
left to do. The lane count is the owner's decision (three building lanes since 2026-11-30, plus this
one audit lane), so the orchestrator has stopped the lane rather than changing what it is.

The audits left a backlog. Rounds 2490–2500 alone filed 117 findings, 55 of them high. Review
2498 groups them into eleven shapes and proposes nine constructions, with an order for building them
(F0 to F6). The three building lanes are taking that order after the work owed by A1613 and A1614.

## Options

1. **The slot becomes a fourth building lane** for review 2498's order, beside the three that take
   owed work. Disk is at 255 of 330 GiB. A fourth building lane's memory has not been measured beside the other three.
2. **The slot stays empty** until new code accumulates, and then audits again.
3. **The slot keeps auditing**, with second readings of areas already audited.

## Recommendation

Option 1, until review 2498's F0 to F2 have landed (the test harness, the crash fixes, the walk and
allowance types, and the shared values), then option 2. The backlog's high findings include walks in
the window's own process that nothing can stop, and they are cheaper to retire by construction early.
