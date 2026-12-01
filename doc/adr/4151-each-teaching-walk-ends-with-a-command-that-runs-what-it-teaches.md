# 4151 — Each teaching walk ends with a command that runs what it teaches

Session 2429, a docs round. Status: **accepted** and **built** in the six walks under
`doc/teaching/` and in `doc/teaching/fixtures/`. Context: review 2398's finding T14; ADR 2002 (the
first walk and its convention), ADR 2003 (what the gate holds and what a note holds). ADRs 4152 to
4154 and Q1528 are unused.

## Context

Every walk opens with a running example and says its strings and figures were "read off the tree".
None ended where a student could do the same: four of the examples existed only as object listings
in the walk, written out by hand by whichever round last checked them, and the only command any walk
spelled was `cargo test -p conformance --test teaching`, which checks the document's names, not the
code the document teaches. A reader could not run the example, and a round re-checking a walk had
to rebuild the file first.

## Decision

1. **The example is a file in the tree where the walk owns it.** The page, glyph, text and PDF/A
   walks' examples are `doc/teaching/fixtures/a-blue-rectangle.pdf`, `av-in-times-roman.pdf`,
   `drucker.pdf` and `invoice.pdf`: the objects each walk lists, with the catalog, the page tree and
   an exact cross-reference table around them, and nothing else. They sit beside the walks because
   they belong to them; no test reads them, so a fixture that changes is the walk's change.
2. **Each walk ends with `## Run it`**: the command, the program or test it runs by path, and what
   it prints. The page and glyph walks run `crates/pdf-model/examples/render_at.rs` (and
   `readback.rs`); the text walk `readback.rs` and two existing tests; the PDF/A walk
   `quorra-transform archive` twice, exiting 0 and 4; the form and signature walks existing tests,
   because the form walk's acts need a viewer and the signature walk's file is in the `doc/pdf.js`
   submodule, which no file in the tree may copy.
3. **The walks' "keeping true" step for the example points at `Run it`** instead of asking a round to
   write the listing out again.

## Consequences

- Running the PDF/A walk's example found its listing had four operands before `rg`
  (`0.8 0 0 0.2 rg`), which the converter now repairs and refuses at no profile; the listing is
  `0.8 0.2 0.2 rg`, and its counts are the run's (141 met, 149 held, sixteen not checked).
- A fixture is a few hundred bytes; `.pdf` is not among the extensions the teaching gate holds to
  exist, so a walk naming a fixture that is deleted is caught by a reader running it, not by the
  gate.
