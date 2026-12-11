# 6557 — Every corpus file that claims PDF/A is judged by both validators at the part it claims

Session 2794. Status: **accepted**, built in `tools/pdfa-claims-census.py` and
`crates/pdf-archive/examples/judge.rs` (`--claimed`). Context: ADR 5821 (the converter's outputs judged
twice); `CLAUDE.md`, *Two questions, two denominators*.

## Context

The corpus gate holds the validator to veraPDF's suites, files built one clause at a time, and they agree.
`tools/archive-cross-check.py` asks both validators about the converter's outputs. Nothing asked about a
file somebody else wrote and called PDF/A, which is the robustness denominator for this lane.

## Decision

1. **The population is the claim.** Every PDF under `doc/corpora`, `doc/pdf.js` and the veraPDF corpus's
   folders that are no test suite (not `PDF_A-*`, `PDF_UA-*` or `Isartor*`) is read for the
   identification schema's `part` and `conformance` in its catalog's packet, by `judge --claimed`, which
   holds a file claiming one of the six targets to it in the same pass. A part this tree does not hold
   (1, 3) is counted and not judged (`target.rs`).
2. **The claim reader is calibrated twice.** qpdf expands every file (object streams off, streams decoded)
   and the expansion is searched for the namespace and a `pdfaid:part`; a file stating a part there that
   the reader did not read is printed. A planted file hides its claim from a byte search (catalog in a
   Flate object stream, packet Flate-encoded) and both readers must name it.
3. **veraPDF runs at the claimed flavour** through `verapdf-census.py`'s bounded runner, and the report
   matches the two by clause as `archive-cross-check.py` does, so three tools read veraPDF one way.
4. **A pairing by ruling is counted, never silent.** `SAME_FAULT` holds a row whose fault veraPDF reports
   under another clause, with the ADR that reads them as one requirement (ADR 6558 is the first).

## Consequences

`python3 -I -B tools/pdfa-claims-census.py <work>` prints the table; no count of it is written down.
Removing one file's failed rows from a copy of the work makes veraPDF's rules appear as veraPDF-only,
which is the check that the empty column is a finding. ADRs 6558 to 6560 rule the first disagreements.
