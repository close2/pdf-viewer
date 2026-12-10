# 2751 — A tolerance read past is said, and a shared /Kids array read once

2026-12-10, `pdf-viewer-lane6`, branch `round-2751` (a1f08731e). The audit lane: 2498-R05, 2498-R01
and Q019's 2194-T04 and T05.

- **2498-R05, re-verified closed**: every site is fixed with its test on this base — Q01 and Q03
  (ADR 5607), Q02's path and text clip (ADR 5607), Q11 (ADR 5848), L02 (ADR 5686, the held-values
  bound and one build per member); U05 U06 Q04 N05 N06 earlier. Nothing built.
- **2498-R01** (ADR 6214): `pdf-syntax` `tree.rs`'s two walks run on `walk::Walk` in `Mode::Once`;
  each node, `/Kids` array and pairs array is entered once under `TREE_OBJECTS` (2^20), and the depth
  is `TREE_DEPTH`, a named cut where it was a silent stop. B03 was on `Walk` already (ADR 5749); L06
  argued closed (ADR 5811: entries parsed once a name, unsimulated). N13 open: the linearizer's
  index-graph walk, which the review keeps as its own site.
- **2194-T05** (ADR 6213): `Interpretation::repaired` carries each class of repair the interpreter
  read past — operands left over, `EMC`/`EX`/`BX` unbalanced, an unresolved property list, a wrong-typed
  `ExtGState` entry, an unreadable transfer function, a form's `/Matrix` or `/BBox` — said by
  `Interpreter::say_repair` at the twelve sites, worded by `viewer-core` beside the reports. Kept out
  of `unsupported`, which `is_complete`, the redaction's Type 3 probe and the converter's photograph
  gate read as "a mark is missing". `RepairClass` derives `PartialEq`/`Ord`/`Hash`; two `markup.rs`
  test asserts follow from it. `pdf_archive::repairs::CUTS` reads the two new bound classes.
- **2194-T04, open**: its classes are logged; the page's report half needs the loaded font to carry
  the classes it logged and the interpreter to say them at `Tf` (ADR 6213, Consequences).
No owner audit file edited. No ledger row changed (§7.8.2, §7.9.6, §7.9.7, §8.4.5, §8.10.2, §14.6.2
stay `implemented`).

**Plants.** T05: six `repair_classes` tests asking the page's report for the class found `[]`.
R01: 1 024 nodes naming one shared `/Kids` array read it 1 024 times (the depth-bounded shape, 65).

**Gates.** `final.sh`, `-p pdf-syntax -p pdf-model -p viewer-core`, with fuzz (`RepairClass`,
`Interpretation` changed) and the Windows lint added: fmt 0, clippy 0, bins 0, nextest 0 (4833
passed, 27 skipped; audit-diff failed 0, expected 0), doc 101, conf 100, fuzz 0, windows 0. Doc: a
public item linked the private `MAX_DEPTH`; conf: `CUTS` lacked the two new bounds, this record's
gates, and Stages 2, 3 and 7 of the page walk. Fixed; doc and conformance rerun on the final source.

**Trap.** A report variant is read by every consumer that matches it with a catch-all, and the
catch-all decides what a new variant means: the converter's `other =>` read a repair as an
undrawn page. A statement of a different kind belongs in a field of its own.

**Left, in order.** (1) T04's report half. (2) R01's N13 (a shared closure across pages). (3) R06's
Y07 worker half (waits on `hayro-jbig2`). (4) R03's C7 gate.
