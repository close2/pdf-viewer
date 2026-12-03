# 4381 — The XFA layout finds a node's members without a scan

Session 2513. Status: **accepted**, built. Context: review 2489-Z01; XFA 3.3 pages 264 and 277;
ADR 4278 (the positioned layout and its node budget).

## Context

`layout::Run::close` sized a positioned container from its members' extents, found by scanning
every node placed on the page so far, once per node closed; `lay_members` found each template
member's instances by scanning every Form DOM child of the node, once per member. Both are
quadratic in a page's nodes. `MAX_LAYOUT_NODES` bounds the count of nodes and not that work, so a
root of 2^15 draws cost about 5 * 10^8 comparisons where the page itself is 2^15 nodes.

## Decision

1. `Run` keeps, beside each layout node, the right and bottom edges its members' extents reach so
   far (`reach`). A member adds its extent to its parent's when it closes, so a node's content box
   is read in one step when it closes. `finish_page` clears it with the nodes.
2. `lay_members` groups the node's Form DOM children by their template container once
   (`BTreeMap<usize, Vec<usize>>`, each group in document order), and each template member takes
   its group. A member listed twice takes its group twice, as before.
3. The test counts the Form DOM nodes looked at (a private counter `lay_out_counting` answers);
   doubling a wide page of draws and subforms at most doubles it. On main it quadrupled
   (12 605 444 to 50 376 708 for 2^11 and 2^12 of each). A counted bound was chosen over a
   processor-time bound because four lanes share the machine, and no child-runner harness has
   merged yet; the close half has no scan left to count.

## Consequences

Layout work is linear in the page plus `n log n` for the grouping. The `xfa_layout` fuzz target
(ADR 4382) reaches `lay_out` for the first time. Nothing calls `lay_out` outside tests and the
fuzz target, so nothing reaches the launch or turn path yet.
