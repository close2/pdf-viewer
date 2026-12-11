# 6400 — A kept field whose binding is not followed sends the XFA resource whole

Session 2774. Status: **accepted**. Context: CLAUDE.md principle 1; ISO 32000-2 Annex K (§K.2);
XFA 3.3 chapter 4 (data binding); the owner's A834 (a redaction physically removes); review 2315
finding E05. Code: `pdf_model::xfa::redaction`'s `shared_elsewhere`; `xfa_form::Datasets::bound`.
Test: `xfa::redaction::tests::a_kept_field_whose_binding_is_not_followed_sends_the_resource_whole`.

## Context

A redaction that empties a field's data value refuses to splice where a field it keeps binds the
same value, since the kept field would then show data the redaction removed. The check asked
`Datasets::bound` with `if let Ok(Some(element))`, so a binding `bound` declines — a SOM step this
module does not follow, such as `$record.F[*]` — read as "bound to nothing". Failing first: a kept
field bound by `$record.F[*]` beside a redacted `F` was spliced. The check had no test of its own.

## Decision

A kept field whose binding is not followed refuses the splice, naming the field and the reason
`bound` gave: what it binds cannot be told, so neither can whether it shares the emptied value, and
the refusal's answer — the resource goes whole — is the one that cannot leave a kept field showing
removed data. A kept field bound elsewhere is spliced as before.

## Consequences

A form whose kept fields bind by a construction this module does not follow loses its whole XFA
resource to any redaction that empties a data value, where it lost only the values before. The
answer widens as `bound` learns more of SOM's grammar.
