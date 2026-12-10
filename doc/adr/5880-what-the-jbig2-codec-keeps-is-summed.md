# 5880 — What the JBIG2 codec keeps for later segments is summed

Session 2709. Status: **accepted** and **built**; supersedes ADR 4322's last paragraph for the
segments the codec stores. Context: ISO/IEC 14492 7.4.1, 7.4.4, 7.3 Table 2; CLAUDE.md principle 3;
review 2493 finding Y03 (round 2705's caveat).
Code: `crates/pdf-sandbox/src/decode.rs` (`jbig2_within_budget`).
Test: `pdf-sandbox` `hostile_codecs::intermediate_regions_held_past_the_budget_together_are_refused_by_name`.

## Premise

ADR 4322 left the running sum of region bitmaps to the fork because "the codec frees a region's bitmap
once it is composed onto the page". That holds for immediate regions. It does not for intermediate ones:
the fork (`hayro-jbig2` at `7e39af4`, `lib.rs`) calls `page_state.store_region` for segment types 4,
20, 36 and 40, and keeps pattern dictionaries, for the page's life, because a later segment may refer to
them. Each is inside `MAX_PIXELS` alone and nothing bounds them together.

## Decision

`jbig2_within_budget` adds the pixels of every intermediate region and every pattern dictionary's
collective bitmap to a running total and refuses the stream by name where it passes `MAX_PIXELS`.
Immediate regions are not summed: ADR 4322's reason holds for them. Symbol dictionaries state no size
in a header field and stay the codec's to bound.
