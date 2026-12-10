# 6055 — A lattice mesh's row is sized from its data, never from `/VerticesPerRow` alone

Session 2731. Status: **accepted** and **built**. Context: ISO 32000-2 §8.7.4.5.6; CLAUDE.md
principle 3; review 2500 finding W04. Code: `crates/pdf-transform/src/redact/mesh.rs` (`read`).
Test: `pdf-transform` `tests/hostile_redaction.rs`
`a_lattice_row_longer_than_its_data_is_refused_by_name`.

## Context

The redaction's lattice reader checked `/VerticesPerRow` only for being two or more and then
reserved a row of that many vertices before reading one. 2^62 overflowed the capacity and
panicked; a smaller huge value aborted on the allocation. Plant on the old reader: the child
panicked with "capacity overflow".

## Decision

Each vertex of a lattice is padded to a whole byte (§8.7.4.5.6 reads vertices as §8.7.4.5.5
does), so a row of more vertices than the decoded data has bytes cannot be read. Such a shading is
refused by name — "its /VerticesPerRow states a row longer than its stream's data can hold" —
and the page with it, which is the redaction's direction for a shading it cannot cut. No new
bound: the data's length is the shading's own figure.

## Consequences

The row is reserved at most at the data's length; the triangles stay under
`pdf_model::mesh::MAX_TRIANGLES` as before.
