# 6479 — A certification path's trust point is the certificate it was validated under

Session 2784. Status: **accepted**. Context: CLAUDE.md principle 1; review 2315 finding E10. Code:
`crates/pdf-signature/src/policy_rules/certification_path.rs` (`attempt`, `owned_path`). Test:
`policy_rules::certification_path::tests::a_trust_point_that_does_not_read_is_unexamined_and_shortens_no_path`.

## Context

E10 read `owned_path`'s `if let Ok(point) = x509::parse(trust_point)` as a trust point of malformed
DER left out of the path silently, the rule then judging a path one certificate short. **The premise
does not hold.** `search` parses each trust point before it asks any path of it, and one that does
not read is counted unexamined there and never reaches `attempt`, which receives the parsed anchor
and validates under it. The `if let Ok` re-parsed bytes that had already parsed, so its `Err` arm
was unreachable, but it read as a discard and would have become one had a caller ever passed bytes
not parsed first.

## Decision

`owned_path` takes the trust point's encoding beside the certificate `search` read it as, and
appends that certificate unconditionally; the second parse is gone. No error path remains to be
typed or reported, because none exists: an unreadable trust point is the unexamined count's, which
keeps the verdict `NotEvaluated` rather than `Broken` (EN 319 102-1's indeterminate, as the module
states).

The test asks the finding's question of the search itself: a trust point of malformed DER alone is
`NoTrustPoint`, one unexamined, no path handed out; beside the root, the root's path is handed out
whole — signer, intermediate, root. It passes on the base as well, which is the refutation recorded.

## Consequences

- Review 2315 E10 is closed as argued, with the construction made unable to drop the trust point.
