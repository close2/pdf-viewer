# 4863 — A form `XObject` is incorporated as §14.7.5.2 says, and part 1 paints no reference `XObject`

Session 2582. Status: **accepted**. ISO 14289-1 section 7.20; ISO 14289-2 section 6.2; ISO 32000-2
§14.7.5.2, §8.10.4, Table 359; ISO 32000-1:2008 14.7.4.2; ADRs 4685, 4687.

## Context

Part 1 section 7.20: "Reference XObjects … shall not be used" and "The content of Form XObjects
shall be incorporated into structure elements according to ISO 32000-1:2008, 14.7.2." The rules
are in the subclause on marked-content sequences as content items (ISO 32000-1 14.7.4.2, ISO
32000-2 §14.7.5.2): a `Do` painting a form that holds content items of its own "shall not be part
of a logical structure content item", and a form painted by several `Do`s is incorporated "only by
the first method". veraPDF fails 7.20-t01-fail-a (`/Ref`) and -t02-fail-a (a form with
`/StructParents` painted three times); the check read neither.

## Decision

- The content survey (ADR 4685) records each form `XObject` a `Do` enters on the page's routes, how
  many times, and whether a `Do` was inside a sequence the parent tree claims (`survey::Painted`,
  filled by `Ledger::enter`). No second walk of the content: the interpreter already resolves the
  name and enters the form.
- `pdfua::xobjects` reads, over every page: part 1, a painted form stating `/Ref`
  (`Unmet::ReferenceXObject`); both parts, a form stating `/StructParents` — Table 359's mark of a
  container of content items — painted more than once or from inside a content item
  (`Unmet::FormIncorporation`). Part 2 has no section of its own, and its section 6.2 binds every
  requirement of ISO 32000-2, where the sentence is a "shall"; ISO 32000-1 prints "may … only".
- "Used" is read as painted. A form no content paints is not used.

## Consequences

7.20-t01-fail-a and -t02-fail-a leave the list. A part 2 input with a form painted twice is now
refused while veraPDF, which reads no such rule for part 2, passes it; the walk counts them.
