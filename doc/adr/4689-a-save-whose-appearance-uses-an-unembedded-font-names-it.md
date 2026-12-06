# 4689 — A save whose appearance uses an unembedded font names it

Session 2557. Status: **accepted**. ADRs 4346, 4358, 4687; ISO 14289-1 section 7.21.4.1; ISO 14289-2
section 8.4.5.5.1.

## Context

With the font rules reading what content streams show (ADR 4687), the viewer's save of a free-text
note on a PDF/UA document kept the claim while its appearance set the text in Helvetica with no
embedded program: the one writer the stricter check found keeping a claim it refused.

## Decision

`ViewState::save` names `Unshown::AppearanceFontNotEmbedded` for an added annotation whose normal
appearance, read as the update writes it, names a font `pdf_font::shown::embedding` finds without a
program, and the claim is removed with that reason. Embedding a program in the appearance would be a
construction of its own and is not this decision. A font named and never shown counts: the reading can
only remove a claim, never keep one the check would refuse.
