# 4103 — A form that leaves only the file's own reports is read once a page

Session 2417. Status: **accepted and built**. Extends ADR 4075 under the owner's amended answer
`doc/questions/A1135`. Code: `pdf-model`'s `content/markless.rs` (`Reading`, `SaidKey`,
`Interpreter::form_reading`, `Interpreter::said`, `Interpreter::dictionary_repairs`),
`content/xobject.rs` (`draw_shown_xobject`). Tests: `tests/hostile_budgets.rs`
(`a_fan_out_whose_bottom_form_does_not_parse_is_decided_once_per_form`,
`a_fan_out_whose_middle_form_does_not_parse_is_decided_once_per_form`,
`a_fan_out_whose_middle_form_names_no_stream_is_decided_once_per_form`,
`a_fan_out_whose_middle_forms_state_unusable_boxes_is_decided_once_per_form`,
`a_fan_out_whose_middle_form_states_an_unknown_keyword_is_decided_once_per_form`, and the two
controls `a_form_decided_once_still_encloses_its_refusal_in_a_sequence` and
`a_fan_out_whose_leaf_shows_text_in_no_font_counts_every_reading`).

## Context

Round 2410's ten-minute `page` fuzz run found two 60 s timeouts, both mutants of the forty-level
`/F Do /F Do` fan-out with one form damaged so that it no longer parses. §7.3.10 reads the object as
null, the form above it invokes "no stream", and `draw_xobject` reports that at every reading. ADR
4075 called any form whose reading leaves a report undecided, so every form above the damage was
read once per path through the fan-out: 2^19 readings of one form in the first file and 2^37 in the
second. Each of the five tests above was killed at 70 s on main.

## Decision

A report is a statement about the file, and the page holds its reports as sets: `report::Notes` and
the document's `RepairLog` each keep an entry once. So a report that every reading of a form would
say identically is said completely by one reading. The question is only which reports are that. A
form's reading is decided to leave nothing **but such reports** when, besides what ADR 4075 admits,
its bytes and those of every form it reaches state only these:

| what | the report | why every invocation says the same |
|---|---|---|
| a `Do` whose name the resources do not define, or define as no stream | Table 86's, by `draw_xobject` | it names the stream's own operand; it is suppressed only inside hidden content, and a form decided here opens no marked content and is reached through no `/OC` |
| a reached form whose `/Matrix` or `/BBox` is not Table 93's numbers, or whose `/Resources` is not a dictionary | a §8.10.2 repair at the invoking content | logged at the content site of the form that invokes it, the same object every time |
| a keyword Table 50 does not list | §7.8.2's "an error shall occur" | a compatibility section is the stream's own (`Machine::compatibility` starts at zero each run), and `BX` is not admitted |

Such a form is **read once a page** under each object it is reached through — the reading's `Do`s log
at that object — and left unread at every later `Do` (`Reading::ReadOnce`, then `Reading::Unread`).
One thing a reading leaves belongs to the invocation and not to the form: a marked-content sequence
records whether a refusal happened inside it (`MarkedSpan::enclosed_a_refusal`, ADR 0573), counted
by `notes_raised`. So the one reading's count of notes raised is kept beside the key, and every `Do`
left unread raises that many again. The control that removes the raise fails.

Reading once, rather than replaying a list the scan collected, keeps one code path for what is said:
the sentences are the interpreter's own, from the same reading a page without a fan-out makes.

## Cost

Nothing on a page that invokes no form. A form `Do` asks the same memo as before; only a form
decided to leave reports looks up one more key. Counted launch is the round's record.
