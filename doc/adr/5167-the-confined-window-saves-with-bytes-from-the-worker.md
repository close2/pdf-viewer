# 5167 — The confined window saves: the worker sends the bytes, this side writes the file

Session 2620. Status: **accepted**. ADRs 4031, 4957, 5125, 5141; `doc/todo/15` row 4.

## Context

The confined window filled fields and, since this round, notes, but said once that nothing was
saved from it. The wire already carried `Command::Save`, `Command::Clock`,
`Command::TypingLanguage`, `Query::SaveReadsTypingLanguage` and `Event::Saved { bytes }`. Round
2615 made the first save that states the typing language ask the person once (ADR 5125).

## Decision

- **Ctrl+S and `s` save through the in-process seam**: `viewer_host::typing::Typing::ahead` over
  the worker's answer, then Table 166's clock (`viewer_host::modification::before`), the language
  where stated, and the save. The question is the in-process window's dialogue, now a function
  (`host::typing_question`) both windows call; the answer is held by the strip, the window's for
  its life.
- **The courier asks `SaveReadsTypingLanguage` only while the document is dirty**, counting the
  batch's own `Event::Dirty`: a save of an unedited document writes nothing a person typed, so
  the answer is false without asking, and the launch's exchanges ask nothing more.
- **The broker writes.** `Event::Saved`'s bytes go to `viewer_host::saving::saved`, beside the
  document and never over it; the worker names no path.

## Consequences

The sentence that a fill is not saved here is gone. A fresh copy encrypted afresh (§7.6) is still
named as unserved. Tests: a filled field saved as `<stem>.edited.pdf` holding the value; a note
typed into a document claiming ISO 14289-1 puts the question, and the tag answered is the
update's `/Lang`, a second save asking nothing. Planted: the write dropped, and the answer
inverted, each failed.
