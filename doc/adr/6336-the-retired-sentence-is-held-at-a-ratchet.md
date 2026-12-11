# 6336 — The retired sentence is held at a ratchet, by the shapes that read as history

Session 2766. Status: **accepted**. Context: CLAUDE.md "Where knowledge lives"; ADRs 1023 (section
5), 1637, 1698; trap 13; review 2312 finding A10. Code: `tools/conformance/tests/retired_sentences.rs`,
`tools/conformance/test-support/comment_text.rs` (the reader `round_numbers.rs` had, moved so both
gates share it). Tests: `retired_sentences::the_reader_is_the_shape_it_states` and
`no_comment_narrates_its_own_history`.

## Context

ADR 1023 section 5 names two classes of comment history whose counts may only fall. The session
ordinal is gated (`spelled_ordinals.rs`, `round_numbers.rs`); the retired sentence was not.
`tools/comment-history.py` counts the session class only, so the population was counted by the
gate's own reader: 251 comment lines in 3525 sources start one of seventeen candidate shapes. Each
was read, and the gate's two lists are the reading (`HELD`, `NOT_HISTORY`): 223 narrate their own
history or their code's, 21 state what a file or a run says before and after, or describe a
checker, and 7 give a standard's retired text. Of the five phrases ADR 1023 lists, three do not
mark history in source comments: of twenty hits each, "this sentence" was history four times, "was
wrong" nine and "no longer" ten.

## Decision

A ratchet, not the rewrite, because the rewrite is 223 sentences in 156 files across most crates,
several of them held by sibling rounds today, and ADR 1023 asks that each sentence's argument move
to its ADR before the sentence goes — a round per crate, as that ADR priced it. The gate counts
sixteen shapes (the seventeenth, `formerly`, had one hit and it was not history), names the 24
other lines a shape starts on by their whole text, and holds each of the 156 files at its count
with `==`. An exemption no shape matches fails until removed; an edited exempt line is counted and
read again. The gate leaves its own file out of its walk. It was calibrated by a planted fixture
and by one planted line in `viewer-host`, which it named.

## Consequences

The count can only fall, a crate per round, largest first (`pdf-model`, then `raster/`,
`pdf-archive`). A comment that uses a shape for something other than history costs one line of
`NOT_HISTORY`, which is the price of a judgement that stays checkable.
