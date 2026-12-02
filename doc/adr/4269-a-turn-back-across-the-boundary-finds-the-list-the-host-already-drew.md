# 4269 — A turn back across the boundary finds the list the host already drew

Session 2458. Status: **implemented**. Context: ADR 4256 (the turn back out by two to three times
its band, and why), ADR 0725 (`HeldLists`: the same bytes are the same `Arc`), ADR 4228 (the worker
keeps the page a reader left), ADR 4171 (`Command::MemoBudget`). It cites no clause and moves no
ledger row: nothing a page draws changes.

## Context

The device's resource caches are keyed by the `Arc`s a `DisplayList` holds (`render-raster`'s
`cache.rs`). The in-process window draws a turn back from the interpretation `viewer-core` kept,
the same `Arc`s, so it uploads nothing. Across the boundary the worker keeps the same page and
re-sends its bytes unchanged, but the host's `HeldLists` held only the pages of the frame on hand:
the page left was forgotten with the frame that left it, its bytes decoded into new `Arc`s on the
turn back, and the device uploaded the page whole again — 8 to 19 ms over the in-process window.

## Decision

**`HeldLists` holds the pages the worker keeps of those it left**, beside the frame on hand: the
pages that left the last frame to leave any (one spread, as the worker keeps one), found by the same
byte-for-byte comparison, which is what lets the untrusted side's bytes stand for "the same list".

- **Bounded by the memo's budget, the one figure a host states for memory kept across pages.**
  `HeldLists::told` takes `Command::MemoBudget` as the worker does; a host that sets nothing keeps
  nothing left, as its worker keeps nothing. The charge is the encoded bytes, the figure this side
  can count without a second statement of the format's size; the decoded list is larger, and what
  bounds it is that no more pages are held than the worker keeps.
- A page that crosses as pixels or a window is still forgotten outright; a page two turns back is
  not held, on either side.
- Interning shared objects across frames, the other cut ADR 4256 named, is not taken: a kept page
  is the whole of the turn back's miss, and it is one comparison of bytes the host already reads.

## Consequences

- `protocol::tests::frames::a_turn_back_onto_the_page_just_left_finds_the_same_arc` and
  `a_memo_budget_of_nothing_keeps_no_page_left` hold the store;
  `tests/confined.rs::a_turn_back_onto_the_page_just_left_hands_back_the_list_drawn_before` holds the
  promise against the real worker, whose bytes for a kept page must not change.
- ADR 4272 has the readings.
