# 4167 — A form whose reading reaches the bound is read once at each depth, and a cycle is decided as one

**Its cycle construction (`Answer::Deciding`, `Known::within`, the provisional list) is restated by ADR 4203** (strongly connected components over an explicit stack, with no depth cut-off; the same answers).

Session 2433. Status: **accepted and built**. Extends ADRs 4075 and 4103; amends the first bullet of
ADR 4104. Code: `pdf-model`'s `content/markless.rs` (`Answer::Deciding`, `Known`, `Bound`,
`Interpreter::form_reading`, `Interpreter::reached_on_chain`, `Interpreter::decide`), with a comment in
`content/xobject.rs`. Tests: `tests/hostile_budgets.rs`
(`a_form_that_draws_itself_twice_is_read_once_at_each_depth`,
`a_cycle_through_a_form_that_inherits_the_pages_resources_is_read_once_at_each_depth`,
`a_fan_out_of_forms_that_reaches_the_depth_bound_is_read_once_at_each_depth`, and the controls
`a_form_that_draws_itself_under_two_names_is_refused_under_each` and
`a_form_at_one_depth_under_two_chains_says_what_each_chain_says`).

## Context

Round 2417's ten-minute `page` fuzz run left the timeout `2a84c760` (18 KB), past 300 s on main. The
file is several documents run together, and recovery picks what each object number resolves to. Page
one draws `/F Do /G Do`. `/F` is a twenty-level `/F Do /F Do` fan-out of forms that mark nothing.
The sixteenth of those forms spells its key `/Resousces`, so Table 93's fallback looks its `/F` up in
the page's dictionary (ADR 0255). That `/F` is the fan-out's top. The first copy's form, with its group, inline image, fontless
text and 20 KB of comments, is not what object 5 resolves to, and none of it is read. Correcting the
one misspelled byte makes the page take 1.3 ms.

So the cause is a cycle sixteen forms long that doubles at every form. ADR 0793 refuses a re-entry
only at `MAX_FORM_DEPTH`, so there are 2^63 paths to the bound. `markless.rs` had two gaps:

1. `decide` answered `Deciding`, and then no, for a form reached again, so every form of a cycle was
   read at every invocation.
2. A form answered yes but invoked where its reading reaches the bound was read at every invocation
   (ADR 4104's first bullet). That gap alone makes a sixty-five-level fan-out with no cycle 2^64
   readings. This was measured: the test was killed at 90 s on main.

## Decision

**A cycle among forms that mark nothing is decided as one.** Such forms invoke the same forms in
every state, because their names are looked up in dictionaries no state selects. ADR 0793's
objection to refusing by identity does not apply to them: that objection is about a state that
changes what a stream invokes. Such a cycle is a chain with no bottom, and its depth below is
`MAX_FORM_DEPTH`. Every form of the cycle reaches every other, so they share one answer. The form
the scan entered the cycle by gives that answer when its own scan ends. Each form decided under it
while it was `Deciding` is held provisionally (`Known::within`, `FormVerdicts::provisional`) and
takes the same answer then. This is the strongly connected component construction. A no stays a
no for every form under it, which is always safe, because a no means the form is read.

**A reading that reaches the bound is read once a page for each `Bound`.** `Interpreter::run`
refuses the stream at the bound. It names a cycle where that stream's identity is already on the
chain, and a depth where it is not (ADR 1411). For a form that marks nothing, that report depends on
only two things:

- the depth of the `Do`;
- which of the streams on the chain above it the form can reach.

A stream the form cannot reach is never at the bound below it. So the key of ADR 4103's read-once
table gains `Bound { nesting, reached_on_chain }`. The reachable set is followed once a page through
`Known::reaches`. A form invoked at the bound itself is always read: its refusal names the label its
`Do` used, and two labels are two reports (ADR 4104's last bullet). That refusal costs nothing.

A key without the chain's part would be wrong. The control
`a_form_at_one_depth_under_two_chains_says_what_each_chain_says` fails with that part removed (it
was run with it planted empty). The page then said only the cycle, and not the depth that `/B`'s
path reaches.

## What is left

- The key's chain part is exact, but it is not bounded by the number of forms. A file can make the
  forms on the chain that a form reaches differ on exponentially many paths. That needs many forms
  at one distance from it, each on some paths' chain and not on others'. No fixture or fuzz input
  has that shape. Such a page is ADR 4077's time problem, which the person cancels.
- `decide` stops at a scan depth past `MAX_FORM_DEPTH` and answers no without remembering it, so a
  fan-out deeper than sixty-five distinct forms is still read on every path. Lifting this needs a
  scan that is not recursive. That is a separate change.

## Cost

A page that invokes no form pays nothing. A form whose reading stays inside the bound asks the same
table as before. A reading that reaches the bound pays one pass over the chain (at most sixty-four
entries) for each `Do`, plus one set of reachable identities for each form, once a page. That set
is quadratic in the forms of a cycle at worst, and is held only for forms whose readings reach the
bound. The counted launch is the round's record.
