# 6589 — A `/UseCMap` stream is the CMap its name identifies

Session 2798. Status: **accepted**, built in `crates/pdf-font/src/stated.rs` (`use_cmap`). Context: ADR 6557's
census, which left this file the one disagreement of its kind; ADR 0298. Clauses: ISO 32000-2 §9.7.5.2 (Table
116), §9.7.5.3 (Table 118) and §9.7.5.4 a); ISO 19005-2 section 6.2.11.3.3; ISO 14289-1 section 7.21.3.3;
TechNote 0010, A025.

## The disagreement

The TWG's `A025-pdfa2-pass-a` claims 2b. Its encoding `CMap`, `Adobe-Korea1-2`, builds on `KSCms-UHC-H` with
`usecmap` in its program, and its `/UseCMap` is a stream whose `/CMapName`, in the dictionary and in the program
alike, is `KSCms-UHC-H`. veraPDF passes it; this tree failed `fonts/cmap-uses-only-predefined-cmaps`, because
`use_cmap` read every stream as another embedded `CMap`. Its sibling `A025-pdfa2-fail-a` has the same shape over
a stream named `Adobe-Custom-1`, and both validators fail it.

## Reading

Part 2's clause lets an embedded `CMap` reference no `CMap` but those the base standard predefines (paraphrased).
Table 118 lets `/UseCMap` be "a stream containing a CMap", §9.7.5.4 a) makes the entry identify the `CMap` the
program's `usecmap` indicates, and the same table gives `/CMapName` as "The name of the CMap", equal to the
program's own. The `CMap` a stream identifies is therefore the one its name names: a stream named in Table 116
carries a predefined `CMap`, and building on it references a `CMap` on the list, a copy of which the file also
holds. TechNote 0010's resolution of A025 limits `usecmap` to the predefined `CMaps` and warns against
referencing other embedded ones, which is the fail file's case and not the pass file's. **Ours was wrong.**

Round 2794's record calls the constraint §9.7.5.3 a). It is printed under §9.7.5.4's heading in both editions'
text in `doc/md/`, and the tree and the ledger cite it as §9.7.5.4 a); so does this.

## Decision

`use_cmap` answers `Permitted` for a stream whose `/CMapName` is in `PREDEFINED_CMAPS`, and `Embedded` for one
naming another `CMap` or none. The dictionary's name is read, not the program's: Table 118 requires the two to
agree, and `cmap_uses_only_predefined_cmaps` reads dictionaries only. No public type changes.

## Consequences

- ISO 14289-1 section 7.21.3.3's check in `pdf_model::pdfua` asks the same function and moves with it.
- The converter answers the row with a refusal by name (`decision/fonts.rs`), which stands for the files the
  row still fails; it writes `/UseCMap` only as a name, so no converter answer is owed.
- Test: `a_use_cmap_stream_is_the_cmap_its_name_identifies` (`pdf-font`), the pass file, the fail file and a
  stream naming nothing, failing before.
