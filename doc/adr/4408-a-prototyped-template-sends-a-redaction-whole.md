# 4408 — A prototyped template sends a redaction whole

Session 2517. Status: **accepted**, built. Context: ADR 4407; ADR 3789 (the XFA redaction empties,
never covers); ISO 32000-2 §12.5.6.23; XFA 3.3 pages 229–231.

## Context

The redaction empties a field's template default in place, at the `value` under the container's
packet element. After ADR 4407 a field may inherit its `value` from a prototype: the content then
lies in the prototype's text, shared by every element that uses it, and nowhere under the field's
own element.

## Decision

`pdf_model::xfa::redaction` sends the resource whole when `Template::prototyped()` says any element
took what it holds from a prototype. Emptying the prototype would change every other user of it;
leaving it would leave a trace §12.5.6.23 forbids. Going whole is the module's existing answer to
an uncertain place.

## Consequences

A hybrid form that uses prototypes loses its whole XFA resource to a redaction rather than a
splice. Splicing such a form needs the redaction to own the copy, which is its own design.
