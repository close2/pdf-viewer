# 5625 — A program is not cut from part of what was shown

Session 2677. Status: **accepted**. Context: review 2380 finding V01; ISO 19005-2 sections
6.2.11.4.1 and 6.2.11.8, ISO 19005-4 sections 6.2.10.4.1 and 6.2.10.9.

## Context

The survey keeps one budget of distinct shown strings for the whole document, and a font met after
it is spent keeps a prefix and says so (`SelectedFont::shown_complete`). Three routes cut a program
to the glyphs the survey saw — the Latin-Greek-Cyrillic pack's subset, the CJK pack's subset and
the re-keyed face — and none asked; a code past the prefix then reached no glyph in the output,
and the validator, which abstains on an incomplete font, could not see it.

## Decision

The three routes refuse such a font by name (`fonts::SHOWN_NOT_ALL_READ`) before anything is cut,
as `sites.rs`, `to_unicode`, `type3_glyphs`, `no_descendant` and `truetype_cmap` already abstain.
A subset of a guessed glyph set would be an embedding the file cannot be shown to need, and the
sections require every glyph shown.

## Consequences

One unit test a route holds the refusal (`fonts::tests`, `fonts::pack::tests`,
`fonts::rekeyed::tests`). Left, the finding's smaller half: the whole-face routes (`face_widths`,
`restate_metrics`, `composite::shown_widths`) still restate widths and ask for glyphs over the
prefix alone.
