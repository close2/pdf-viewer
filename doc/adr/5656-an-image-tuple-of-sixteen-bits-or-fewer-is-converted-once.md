# 5656 — An image's sample tuple of sixteen bits or fewer is converted once

Session 2681. Status: **accepted** and **built**. Context: ISO 32000-2 §8.9.5 (sample data and
`/Decode`), §8.6.6.4 and §8.6.6.5 (a tint transform is a function of the tint values alone), Table
87's sixteen-bit depth, CLAUDE.md principles 2 and 3; review 2493 finding Y02, review 2498's C9 and
its finding that under ADR 1809 these are "work to price so that a tabulation replaces evaluation
where it is cheaper"; ADRs 0220, 1809, 1469; `doc/questions/A1743`. Code:
`crates/pdf-model/src/image/convert.rs` (`SampleMemo::exact`, `EXACT_KEY_BITS`),
`crates/pdf-model/src/image/unpack.rs` (`unpack`'s memo choice, `resolved_sample`'s key). Test:
`pdf-model` `images_suite`'s `hostile_images::a_sixteen_bit_separation_converts_each_value_once`.

## Context

`unpack` converts per sample wherever neither shortcut applies, and memoised only tuples of at most
four components at at most eight bits, in a hashed table that two tuples sharing a slot evict from.
A sixteen-bit `/Separation` or `/DeviceN` image had no memo at all, so its tint transform ran once a
pixel: up to 2^28 runs of a calculator program of up to 65 536 instructions.

## Decision

1. **The memo's key packs each component in eight bits, or sixteen at that depth**, and a memo is
   supplied wherever the whole tuple is at most 32 bits: sixteen-bit images of one or two
   components now have one.
2. **Where the tuple is at most sixteen bits and the image has at least as many pixels as a tuple can
   spell, the memo is exact** (`SampleMemo::exact`): one slot per tuple, indexed by the tuple, so each
   is converted at most once. A sixteen-bit one-component image converts at most 65 536 times
   whatever its size; an eight-bit two-component one at most 65 536 too.
3. **A wider tuple stays on the hashed memo**, and its conversions are bounded by its pixels. That
   half is not refused: ADR 1809 makes time inside the confined worker the person's to stop, and
   review 2498 reads Y02 as work to price rather than a refusal to add. Where such a decode runs in a
   host with no stop, A1743's work allowance for host-side reads is what bounds it, and that is owed
   with review 2498's R12 sites (its group F1), not here.

## Consequences

- An exact table is 2^16 slots, about 1.5 MB, made only for an image of at least that many pixels,
  so a small image keeps the proportioned hashed table.
- No colour changes: an exact slot answers the conversion the tuple would have had.
