# 4065 — `DeviceCMYK` at part 2 takes the inks, and the `DeviceN` formula is a loss

Session 2407, an archive round. Status: **implemented** (`pdf-transform`: `archive/prepare.rs`, the
stand-in press at every part; `archive/supplied_cmyk.rs`, `Reach`; `archive/decision.rs`,
`Loss::CmykByFormula`; `archive/decision/colour_and_graphics.rs`, `cmyk_answer_under_part_two`).
Context: review 2390 Q01; ADRs 1153, 2130, 2518, 2700, 2701, 2747, 2749, 2795; the owner's A48 and
A780. It **revises** ADR 2747 section 2's "Part 2 is not offered it" and ADR 2795 section 2 item 3.
Clauses: ISO 19005-2 sections 6.2.4.2 and 6.2.4.3; ISO 32000-2 §8.6.5.6, §10.4.2.1, §10.4.2.5.

## Context

A part 2 page painting `DeviceRGB` and `DeviceCMYK` takes the shipped sRGB intent (ADR 1153), and its
`DeviceCMYK` marks took the `DeviceN` `/DefaultCMYK` whose tint transform is §10.4.2.5's formula,
as `Decision::Stated`. §8.6.5.6 has the default "shall be used", so this renderer drew every such
mark through the formula, where it drew the source through its assumed inks: process magenta moved
from (236, 0, 140) to (255, 0, 255), 115 levels. ADRs 2747 and 2795 kept the `DeviceN` default at
part 2 because it "states no press"; neither asked what the page then draws.

## Decision

1. **Part 2 takes what part 4 takes.** The stand-in for a supply is prepared at either part for
   every `DeviceCMYK` use: the inks' `ICCBased` default as a statement (ADR 2747), the shipped or
   configured press as `press-assumed` (ADR 2518), a supplied press as the operator's statement,
   each with ADR 2749's overprint-mode accounting. Only part 4 photographs pages (ADR 3358).
2. **The `DeviceN` default is the loss `cmyk-by-formula`.** It is prepared only where no `ICCBased`
   default can be (a mark overprinting under mode 1 whose mode may not be written 0, a bounded walk),
   and its decision is `Authorised`/`Unauthorised` on that loss. The part 2 row's `discard`
   authorises it; `state-every-loss` takes it and states it on its page, every other shipped
   profile refuses it. The owner's A48 conditions (reported, recorded in `xmpMM:History`) still hold.
3. A supplied press at part 2 now goes through part 4's decision, so its overprint-mode cost is named.

## Consequences

A part 2 output that took the formula before now draws its `DeviceCMYK` within a level of the
source; one that cannot take the inks and is converted under a profile refusing the loss is refused
by name. `tests/archive/drawn_through_the_intent.rs`
`a_page_painting_device_rgb_and_device_cmyk_draws_as_its_source_at_part_two` failed with 115 levels
before this change.
