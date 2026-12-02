# 2467 — The ledger rows changed since the clause audits, audited

2026-12-02, worktree `pdf-viewer-audit`, on main at `9ebee2e2c`. This was a read-only audit of the
72 rows of `doc/conformance/ledger.toml` that changed since review 2282 (`a4dfab698`). Eighteen of
them moved to `implemented`. Review: `doc/reviews/2467-ledger-rows-since-the-clause-audits-audit.md`,
with findings `2467-L01` to `L06` (1 medium, 5 low). Every changed row is listed there with its
verdict. 70 rows hold, some of them with a finding noted beside; §13.4 and §12.7.3 do not.

- **L01 (medium).** §13.4 moved to `implemented` on "the clause's last shall". Its note still says
  that /Rate's magnitude is not honoured. Table 307 defines that magnitude as the movie's initial
  speed, default 1.0.
- **L02.** A rich media /View that references no object does not fall back to the first of
  /Views. That breaks §7.3.10, and a snapshot the producer stated is lost.
- **L03.** §12.7.3's note says /XFA is not read, which contradicts K.1's row. Its newly cited test
  is an XML entity test.
- **L04.** `invoked_view`'s doc opens with another function's sentence.
- **L05.** §12.10.4's exclusion of method 9821 is stated but no test holds it.
- **L06.** The approved §13.7 errata are still verdicted as "inside the exclusion".

Every citation of a changed row resolves to a file and to a `fn`. The 29 quotations new to these
rows' notes are verbatim against `doc/md/`. Two Sonnet subagents surveyed the cited tests. I
checked four of the second census's flags and two were wrong, so no finding rests on that census
alone.

Nothing was fixed. No owner question was asked.

Ledger: no row moves; no code changed.

**Gates.** None ran. The brief forbids every `cargo` command in this round, and the round changed
no code: it added one review, its findings file and this record. No gate ran (0 of 0).
