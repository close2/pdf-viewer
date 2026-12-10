# 5945 — A Private Use character's `/ActualText` stays the content-stream fence's refusal

Session 2717. Status: **accepted**.
Context: ISO 19005-2 section 6.2.11.7.3; ISO 32000-2 §14.9.4; ADR 5858 (the row judges each
showing), ADR 2889 (a Private Use `/ActualText` removed), ADR 0816 (the fence).

## Context

ADR 5858 made `fonts/actual-text-covers-private-use-characters` report any showing no replacement
text covers, and asked lane 4 what a 2a conversion does about it.

## Decision

Nothing new: the row is in `content_stream_fences.rs`'s `REFUSED_BY_NAME` with
`ACTUAL_TEXT_IS_ON_THE_PAGE`, and that is its answer. An `/ActualText` covers a span of the
producer's content stream (§14.9.4), and its value states what the Private Use character was for —
which the file does not say and Level A exists to require. ADR 2889's remedy is the opposite case (an
`/ActualText` that *states* a Private Use value is removed) and does not reach this one.

## Consequences

- Test: `a_private_use_character_no_actual_text_covers_is_refused_at_the_content_stream_fence`, a
  pin rather than a fix (it passed when written); no output is written, so there is nothing for a
  second judge to read.
