# 5766 — Table 15's `/Size` sentence is re-argued, and the construction that obeys it waits on Q2196

Status: **accepted** (the departure stands; its ground is rewritten). ISO 32000-2 §7.5.5 (Table
15), §7.3.10, §C.4; `CLAUDE.md` principle 5; ADRs 0048, 1035, 2346, 2362; `doc/questions/Q2196`.

## Context

Table 15's `/Size` row ends "Any object in a cross-reference section whose number is greater than
this value shall be ignored and defined to be missing by a PDF reader." ADR 2346 kept the departure
on three grounds: obeyed, the sentence rebuilds 65 corpus documents from the very objects it
ignored; it costs `issue15716.pdf` its page; and the repair that would keep that page would empty
the sentence of effect.

## The argument, read again

- **The 65 rebuilds are §C.4 working, not the sentence failing.** A section whose entries all lie
  past its `/Size`, or whose catalogue does, leaves a table that names no catalogue — a damaged
  table — and §C.4's rebuild "by scanning all the objects in the file" is the licensed answer. The
  rebuild discards the table, so there is no section left for the sentence to apply to; nothing
  contradicts it. The 20× instruction count ADR 2346 §3 measured falls on those 65 files only, none
  in `launch_path`'s set.
- **`issue15716.pdf`'s lost page is evidence about its producer** (principle 5): it numbers its page
  above the `/Size` it wrote, and the standard defines those objects missing. That other readers draw
  the page is agreement among readers, not a clause.
- **"A rule that does less harm the more of a table it removes"** describes the repairs' licence,
  not a reason to leave a `shall` unexecuted.
- **ADR 2346 §5's writer hazard is already closed**: every writer numbers a new object from
  `XrefTable::next_object_number`, which counts every number a section stated (ADR 2362), so an
  ignored number only needs to stay counted there.

So the ground ADR 2346 stood on no longer holds, and the sentence can be obeyed properly.

## Why it is not applied in this round

The construction was built and tested, and is kept as a 208-line patch among the round's files:
`Section::ignoring_past_size` drops each in-use entry numbered above the `/Size` of the dictionary
its section is read with, keeps the number in `highest_stated_number`, and leaves the existing
repairs to rebuild a table that then names no catalogue. Two tests from the sentence passed —
object 6 under `/Size 5` is the null object while object 5 is read, and a catalogue numbered past
`/Size` is found by the rebuild. **One test failed**: the owner's audit test
`cross_references.rs::an_explicit_current_entry_past_size_is_retained_by_the_chosen_departure`
(commit `197def169`, "audit: verify departure choices") pins the departure's behaviour. An audit
test is not edited to make a change pass (the round rules), so the change was taken back and
`doc/questions/Q2196` asks the owner whether the departure ends.

## Decision

`departed` stands, on the owner's audit test rather than on ADR 2346's argument, until Q2196 is
answered. A *yes* owes: the patch applied, the audit test retired or rewritten by the owner, the
row moved to `implemented` with the two tests, and the corpus census `size_census` re-run to name
the documents whose pages change (ADR 2346 §2 counted 66).
