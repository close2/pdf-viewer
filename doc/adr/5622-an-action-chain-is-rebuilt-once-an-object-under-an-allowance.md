# 5622 — An action chain is rebuilt once an object, under an allowance

Session 2677. Status: **accepted**. Context: review 2500 finding W07; ISO 32000-2 §12.6.2 Table
196; CLAUDE.md principle 3.

## Context

`archive/actions.rs`'s `survivors` rebuilds each action chain a target forbids part of. It followed
`/Next`, which Table 196 lets be an array, with a path set and a depth of 32 and nothing else: an
action whose `/Next` is `[2 0 R 2 0 R]` at every level is entered once a path, two to the
thirty-second, and a removed action's kept tail is spliced into its parent's, so the rebuilt array
grows as the paths do.

## Decision

1. **Once an object a position.** What an action object became is remembered for the position being
   rebuilt (`Walk::rebuilt`), with the height of its longest chain, so a second naming costs one
   lookup and the 32-link bound is still asked at the depth of the second naming. A finished object
   cannot reach the path, so the self-reference refusal is unchanged. A removal is reported once a
   position rather than once a path.
2. **An allowance, counted.** `REBUILD_ALLOWANCE`, a million units over the whole conversion: one
   for each action entered and one for each surviving action moved into a tail. A removed action
   named twice by its parent performs its survivors twice (§12.6.2 performs every action in a
   `/Next` array), so that sequence can still double at each level; past the allowance the
   conversion is refused by name (`REBUILD_PAST_ALLOWANCE`), not built. The allowance also bounds
   many holders naming one long chain, which the per-position memory does not.

## Consequences

`actions::tests` counts the work on two thirty-level doubling chains: kept actions cost tens of
units, and removed ones are refused at the allowance. Reopen if a corpus document is refused by
the allowance.
