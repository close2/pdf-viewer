# 4685 — The content survey rides the interpreter's ledger

Session 2557. Status: **accepted**. ADR 1055 (the ledger); `doc/questions/A61`; ADR 4687; `doc/todo/81`
step 3.

## Context

ISO 14289's content rules — every mark tagged or an artifact (part 1 section 7.1, part 2 sections 8.2.2
and 8.3.1), and the font rules bound to glyphs "referenced from a content stream" — need a pass over a
page's content streams, the forms it draws and the Type 3 glyphs it shows. `pdf-archive` has such a pass
for ISO 19005, a token walk of its own over `pdf_model::content::reader`; it lives above `pdf-model`,
where `pdf_model::pdfua` cannot reach it. A second walk in `pdf-model` would be a second reading of which
stream is entered where, which resource dictionary is in force and which font a `Tf` selected — the
questions the interpreter already answers for every page it draws. `doc/questions/A61` declined an
observer of the interpreter's state and accepted the ledger, a record kept at the places the interpreter
has already produced a fact.

## Decision

`pdf_model::content::survey` is a part of the `Ledger` (`Ledger::surveying`), filled at three places the
interpreter has already produced the fact: the operator `run_operator` is about to dispatch (a painting
operator, a show, `sh`, an inline image, the `Do` of an image), with the marked-content sections open
around it; the font a `Tf` or Table 57's `/Font` named, kept on the text state as the dictionary rather
than the loaded program; and each `Do`, around which the open sections are pushed so a form's marks stand
by the sections that enclose its invocation. Routes come from the ledger's own frames: only a page's
content and its forms are judged for standing; fonts are recorded on every route. `content::survey`
interprets a page with a surveying ledger and discards what was drawn; with a ledger present, the
divided and markless fast paths stand aside as they do for the lookups (ADR 1055).

## Consequences

- One reading of the content: the check sees exactly what the renderer runs.
- Launch is untouched: nothing on the open path asks for a survey (only `pdfua::check`, which writers
  run); a reading with no ledger pays one `Option` test per operator, and every text state carries one
  `None` word.
- A survey's strings are bounded by `MAX_SHOWN_BYTES`; past it the font rules judge nothing.
- Cost: a check interprets every page, images included. The corpus walk is the measure.
