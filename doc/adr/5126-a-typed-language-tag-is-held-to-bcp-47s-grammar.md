# 5126 — A typed language tag is held to BCP 47's grammar

Session 2615. Status: **accepted**, built in `pdf_model::pdfua::is_language_tag`. Context: ADRs
0724, 4603, 4941, 4957, 5125; ISO 32000-2 §14.9.2.2; RFC 5646 sections 2.1 and 2.2.9.

## Context

§14.9.2.2 makes a language identifier "a Language-Tag as defined in BCP 47". The check every entry
of a *stated* language shares — `--typing-language`, `update --lang`, the wire, the C ABI and the
language question's answer — read only a shape: subtags of one to eight letters or digits, the
first of letters. It admitted forms such as `de-AT-a`, `en-ab1` and `de-419-DE`, which RFC 5646's
grammar has no production for, while `structure::well_formed_language_tag` already judged that
grammar for every `/Lang` this tree reads (ADR 0724) — two answers to one question.

## Decision

`is_language_tag` is `structure::well_formed_language_tag`: one grammar, as that function's own
comment asks ("may not have a second grammar"). Well-formed, not valid (section 2.2.9): the
registry is not consulted, so a subtag registered after this build is still a tag.

## Cost

A tag the shape check admitted and the grammar does not is now refused where it enters, with the
same sentence; no fixture in the tree used one.
