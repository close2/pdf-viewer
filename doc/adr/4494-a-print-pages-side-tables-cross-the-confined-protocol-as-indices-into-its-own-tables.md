# 4494 — A print page's side tables cross the confined protocol as indices into its own tables

Session 2529. Status: **accepted**. Completes ADR 4477 point 4; ADRs 0607, 4289, 4493, 4495.

## Context

A side-table mark names its command by the `Arc` it shares (ADR 4477 point 3). Across the confined
protocol the list is encoded and decoded, so the host's commands hold new `Arc`s and a mark copied
as it stands would match nothing: a confined print wrote every glyph as a path.

## Decision

1. `Reply::PrintPage` carries `glyphs`, `images` and `unmarked_glyphs`, encoded after the list in
   the same bytes (`display_list::encode_marked`).
2. **A mark crosses as an index into the page list's own path or sample table**, which the encoder
   already interns by address; the decoder hands the mark the very `Arc` its table rebuilt, so the
   host's spool matches by pointer exactly as the in-process one does. An index is checked against
   the table the decoder read, like every other index of the format.
3. A mark whose outline or samples the page's tables do not hold — one in a companion list, which
   has tables of its own — is not written: that fill stays a path, that image PNG, which is ADR 4477
   point 3's "costs text and never a mark on paper".

## Consequences

A confined print writes glyph runs and may pass JPEGs through like an unconfined one. The marks add
to the message their own fields only; the outlines and samples are not sent twice.
