# 6213 — A tolerance the interpreter reads past is said in the page's report

Session 2751. Status: **accepted** and **built**. Context: CLAUDE.md principle 1 (no silent error
swallowing); trap 5; ISO 32000-2 §7.8.2, §8.4.5, Table 93, Table 352, §14.6.2; review 2194 finding
T05; ADR 3477 (one channel for every repair). Code: `crates/pdf-model/src/content/report.rs`
(`Interpretation::repaired`, `Notes::repair`), `crates/pdf-model/src/content/run/notes.rs`
(`Interpreter::say_repair`), `crates/viewer-core/src/report.rs` (`describe_repair`), `crates/pdf-syntax/src/repair.rs` (`RepairClass`
compared and ordered). Tests: `pdf-model` `content_suite` `repair_classes::*` (six of them now also
ask the page's report), `viewer-core` `report::tests::a_repair_is_said_with_its_clause_and_what_was_read`.

## Context

Review 2194's T05 named eight tolerances of the interpreter: operands left over in front of an
operator; an `EMC`, `EX` or `BX` balancing nothing; a `BDC` naming a property list the resources do
not hold; an `ExtGState` entry of the wrong type; an unreadable transfer function; a form's
malformed `/Matrix` and unusable `/BBox`. ADR 3477's rounds logged each as a class on the
document's repair channel, which the validator reads. The viewer's own report — `Unsupported`,
which `viewer-core` words for the person reading — still said nothing, and two doc comments claimed
"the page says so". Plant on this base: six `repair_classes` tests asking the page's report for the
class found it empty (`[]`).

## Decision

1. **One list, `Interpretation::repaired`**, of the `&'static RepairClass` the channel logs, each
   once, in order. The class already holds the clause and the sentence of what was read instead, so
   a second wording per site would be a second place to drift.
2. **Apart from `unsupported`, not a variant of it.** `unsupported` means a mark is missing:
   `is_complete` is its emptiness, the redaction's Type 3 probe refuses a glyph on its first entry,
   and the converter's photograph gate reads every variant it does not name as a page left undrawn.
   A repair leaves nothing undrawn, and a variant would have changed each of those verdicts.
3. **`Interpreter::say_repair` logs and says**, and the eight classes' twelve sites call it. Sites
   whose tolerance already has a report of its own (`ColourOperands`, `OperandShortfall`, …) keep
   `record_repair` alone: the same fault said twice is noise. Not counted by `note`: it is no refusal
   for a marked-content sequence to have enclosed, nor for a form read once to remember raising.
4. `viewer-core` words each class beside the reports (`describe_repair`). `RepairClass` derives
   `PartialEq`, `Eq`, `PartialOrd`, `Ord` and `Hash` over its three `&'static str`, which the set
   needs.

## Consequences

- Left: review 2194's T04, the font program's tolerances (a collection cut to one face, failed
  hinting, rewritten Font DICTs). They are logged by `pdf-font` on the channel, but a font is loaded
  once per document and drawn by many pages, so a page's report learns of them only if the loaded
  font carries the classes it logged and the interpreter says them where `Tf` selects it. That is
  the next round's construction, adding to the same list.
