# 6005 — The path search charges every placement, and does not place what reaches no anchor

Session 2725. Status: **accepted** and **built**. Context: RFC 5280 section 6.1; CLAUDE.md
principle 3; review 2499 finding G01; ADR 1039. Code: `crates/pdf-signature/src/trust.rs`
(`MAX_STEPS`, `Search::placed`, `Search::reach`, `reach`, `Search::extend`). Test: `pdf-signature`
`tests/hostile_paths.rs` `a_search_that_meets_no_anchor_is_bounded_by_its_steps`.

## Context

`MAX_STEPS` was charged only inside `walk`, which runs only when an anchor's name equals the
top certificate's issuer. A CMS carrying sixty-four distinct certificates that each name `X` as
subject and issuer, a target issued by `X` and no anchor named `X`, made `extend` visit every
ordered selection of up to seven of them, about 4.4 × 10^12 nodes, charging nothing. The plant
(13 KB of certificates) ran against the old search did not return within 20 s.

## Decision

1. **Every candidate placed on a prospective path is counted** (`Search::placed`) under the same
   `MAX_STEPS` the walks' certificates are, and shared with `crl_signers`' inner search as
   `steps` is. A separate count rather than `steps` itself, because `examined` is what a report
   says the walks looked at, and seven tests derive its value from section 6.1's order.
2. **A candidate whose names reach no anchor within the path's remaining length is not placed.**
   `reach` relaxes, once per possible path length, the fewest further certificates above each
   candidate before an anchor's name is its top's issuer. It reads names only — not the
   no-duplicates rule, not a signature — so it never exceeds a real path's length, and pruning on
   it loses no path the walk would accept. The plant now places nothing and returns
   `NoPathToAnyAnchor { examined: 0 }` at once.

## Consequences

- Reporting a search stopped by the bound as a cut rather than as `NoPathToAnyAnchor` is G10's
  (the candidate cut at 64, reported through the same route) and is left with it.
- `reach` costs `MAX_PATH_LENGTH` passes over the candidates' pairs per search, at most 8 × 64²
  name comparisons, beside a search that already compares every anchor's name per node.
