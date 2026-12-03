# 4329 — Loads nest to the reference bound, `/W` is summed checked, and a lattice row is reserved by its bits

Session 2502. Status: **accepted**. Context: review 2490 findings N01 and N11, review 2495 finding
L09, ADR 4325.

**N01.** `Document::get` can load another object while loading one, through §7.3.8.2's indirect
`/Length`, an indirect `/Filter` or `/DecodeParms`, or an object stream. Each such load is several
frames of the stack. The per-thread set of objects being loaded already caught a cycle, and its
length is the depth of the loads, so `begin_loading` now answers `Loading::TooDeep` at
`MAX_REFERENCE_DEPTH`, the bound a chain of references meets in `resolve`. The load past it is
§7.3.10's null under the existing `syntax/reference-chain-too-deep`, not a class of its own,
because the class's sentence already says what was read. 20 000 chained streams on a 1 MiB stack
now end in that repair, not in an abort.

**N11.** Table 17's `/W` sum is taken checked, and a sum no `usize` holds refuses the section, so
the file is read by its headers. A width above eight bytes is not refused: `RecordLayout` already
reads a record no location can hold as a repair, and the table does not forbid the width. The
`/Index` total beside it saturates.

**L09.** A Type 5 lattice row is reserved for at most as many vertices as the stream's remaining
bits could carry at two coordinates each. A `/VerticesPerRow` of 2^60 no longer overflows the
reservation and 2^40 no longer asks for terabytes. The width itself is still the file's: a row the
stream cannot fill ends the reading as it always did.
