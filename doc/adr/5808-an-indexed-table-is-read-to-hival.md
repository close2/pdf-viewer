# 5808 — An `Indexed` table is read to m x (hival + 1) bytes and no further

Session 2700. Status: **accepted** and **built**. Context: ISO 32000-2 §8.6.6.3, CLAUDE.md
principle 3; review 2491 finding Q10, review 2498's R03.
Code: `crates/pdf-colour/src/colour/parsing.rs` (`parse_indexed`, `MAX_HIVAL`).
Test: `pdf-colour` lib `colour::tests::an_indexed_table_is_read_no_further_than_hival`.

## Decision

§8.6.6.3 indexes the table "by integers in the range 0 to hival" and adjusts any index outside it
"to the nearest value within that range", so no byte past m x (hival + 1) is read. A lookup string
is cut there; a lookup stream is decoded with `Document::decoded_prefix` (ADR 5687) to that length,
so a stream that inflates to a gibibyte costs its table and no more. hival is taken at most 255 for
the length ("hival shall be no greater than 255"); how a larger hival or a short table is reported
stays review 2333's K03.
