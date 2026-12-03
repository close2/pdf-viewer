# 4397 — The validator reads a cut as "not fully read", and the gate holds every bound mapped

Session 2515. Status: **accepted**. Context: the owner's `doc/questions/A1746` (option 1),
ADR 3477's closing gate, ADR 4393.

**The decision.**

- `pdf_archive::repairs::CUTS` lists every bound class the reader crates declare, by name. Being
  listed is the whole mapping: a cut reads as "not fully read", and the table's type admits no
  row, so no bound can be mapped to a breach of the base standard.
- `pdf_archive::Report` carries `cuts`, the cuts the document's log held when the report was made.
  The verdict does not read them; the rendering lists them under "not fully read", each with its
  bound, its place and what was not read.
- ADR 3477's closing gate (`tools/conformance/tests/repair_classes.rs`) reads every
  `bound_classes! { … }` block under `crates/*/src`, and fails on a bound no entry of `CUTS`
  names, an entry naming no bound, a name listed twice, or a name outside its crate's family.

**Why a list and not a table of rows.** The owner's answer fixes the reading of every cut: "not
fully read, never breaks the base standard". A table with a row column would admit the reading the
answer forbids; a list cannot.
