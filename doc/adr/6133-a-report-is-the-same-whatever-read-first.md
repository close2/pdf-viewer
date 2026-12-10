# 6133 — A report is the same whatever read first

Session 2741. Status: **implemented**. Context: `crates/pdf-syntax/src/repair.rs` (`RepairLog`,
`SITES_KEPT_PER_CLASS`), `crates/pdf-archive/src/examination.rs` (`read_whole`, `unlisted`),
`crates/pdf-archive/src/repairs.rs` (`decode_every_stream`); ADR 3477, ADR 0789, ADR 6085.

## The defect

The reader logs a repair when a read makes it; the log is the document's, it only grows, and the
rows that read it (`conformance/adheres-to-the-base-standard` and the rows ADR 3477 maps) report
what it holds. A report therefore depended on the schedule of the reads in two ways.

- **The bound kept arrival order.** The log kept the first 4 096 sites of a class and counted
  the rest, so which sites a report named depended on which read came first. No file of either
  corpus passes the bound; a unit test and an examination test show it.
- **The whole read was not whole.** `read_whole` is asked by every log-reading row so that the
  log is the whole file's, but some rows read what it did not: the action rows decode the
  outline's titles (`syntax/text-string-undecodable`), and rows following a reference reach an
  object a cross-reference section declared and never listed, which is found by its own header
  (`syntax/xref-offset-searched`, ADR 0789) and whose stream may be repaired as it is read. Such a
  repair was in a report when that row — of this examination, or of an earlier target's on the
  same document — had run first, and absent otherwise. This is what moved round 2735's report.

Measured over both corpora (4 385 files, six targets) by a temporary probe that examined each
target on a fresh document, on one document in table order, and in reverse: 9 files' reports
differed by order before, none after.

## Decision

1. `RepairLog` keeps the **least** 4 096 sites of a class (and of a bound's cuts) in `Site`'s
   order, which is the file's, and counts the recordings at every other site. A site is inserted
   and the greatest let go, so the kept set is the same whatever the arrival order. Of two cuts
   of one bound at one site, the one kept is the least by spent and figure, not the first.
2. `read_whole` also reads the objects a reference reaches that `objects()` does not list —
   followed from every listed object and the trailer, each identifier once — decodes their
   streams with the rest, and reads the outline. `objects()` stays the table's population: ISO
   19005-2 and ISO 19005-4 section 6.1.4 exempt an object no section names, and this changes
   only what the log holds, never what a row binds.

The second is a closure kept by construction only for the reads named. A row that comes to call
a reader that logs — a `pdf_model` reader decoding a text string is the common case — owes the
same read here; `tests/log_order.rs` holds the two found, and the probe is the instrument.

## Reports changed (fresh examination against before), every one explained

- Five files' base-standard row at the first target examined goes from met to failed, now
  naming the text strings the outline holds that do not decode (`MOZILLA-1671648-0`, `wp592`,
  `issue14267`, `xfa_filled_imm1344e`, `isartor-6-1-6-t01-fail-a`); later targets already did.
- Four files gain at their earlier targets the sites of objects found by their own header, and
  the repairs of their streams (`027613`, `117202521857413588359819480739728143692`,
  `UnknownFilter-xrefstm`, `poppler-937-0-fuzzed`); the row was already failed.
- `JA1-1996-PDF` and `JA3-1998-PDF` gain at every target the objects only a reference reaches,
  found by header (15 → 21, 9 → 13 sites) with their streams' extents read from `endstream`
  (6, 4): objects no row of any target had followed. The row was already failed.

No other report of the 4 385 changed, at any target.

## Cost

Over round 2735's thirty dearest, every target examined in turn on one document, instructions
retired (`perf stat -e instructions:u`, one thread): 569.91 G before, 574.29 G after (+0.77 %),
the reference walk and the outline read once per examination. The price of a report that is a
function of the file.
