# 5654 — The CFF writers read each Private DICT and Subr INDEX once

Session 2681. Status: **accepted** and **built**. Context: Adobe Technical Note #5176 sections 5,
18 and 19 and Table 23 (as ISO 32000-2 §9.9 names it), CLAUDE.md principle 3; review 2492 finding
U04. Code: `crates/pdf-font/src/cff.rs` (`Parts::read`, `FontDictParts`, `PrivatesRead`,
`privates_shared`, `subrs_unread`, `with_advances`), `crates/pdf-font/src/cff_stretch.rs`,
`crates/pdf-font/src/cff_cids_given.rs` (the read-back), `crates/pdf-font/src/embed/cff.rs`
(`Closure::of`), `crates/pdf-font/src/embed/reach.rs`. Tests: `pdf-font` `tests/hostile_programs.rs`'s
`the_subsetters_reader_reads_a_shared_private_dict_once`,
`the_subsetters_reader_reads_a_shared_subr_index_once` and
`restating_an_advance_copies_a_shared_subr_index_once`.

## Context

A CID-keyed CFF's `FDArray` may hold 65 535 Font DICTs, and each names a Private DICT whose `Subrs`
is an offset from that DICT's own start. So 65 535 Font DICTs may name one Private DICT, or 65 535
Private DICTs may locate one Subr INDEX, of 65 535 items, in about a mebibyte. The writers read the
Private DICT and its INDEX once per Font DICT — `Parts::read` as slices, `with_advances`,
`cff_stretch` and `cff_cids_given` as copies, and `misstated_entry`'s check once per Private DICT —
so their memory or their time was the product of the two counts, about 64 GiB. The subsetter's
"keep every subroutine" path filled a set per Font DICT of the whole INDEX, the same product.

## Decision

1. **Each Private DICT is read once by the (size, offset) its `Private` entry states, and each Local
   Subr INDEX once by its offset in the program**, and every Font DICT that names the same one shares
   it (`Rc`). `Parts::read` memoises both in `PrivatesRead`; the copying writers take
   `privates_shared`; `misstated_entry` checks each INDEX once.
2. **The read-back of `with_cids_given` compares each pair of shared reads once**, by identity, so
   the proof costs what the distinct structures cost.
3. **The subsetter keeps every subroutine only of the Font DICTs a kept glyph uses**: only those are
   written.

## Consequences

- What the writers read is bounded by the program's own bytes. A CID-keyed program whose `FDArray`
  passes 256 entries still reads: FDSelect's `Card8` makes the rest unreachable, and they cost what
  their bytes cost.
