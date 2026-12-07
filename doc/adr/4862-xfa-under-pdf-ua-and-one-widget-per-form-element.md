# 4862 — XFA under PDF/UA, and one widget per `Form` element

Session 2582. Status: **accepted**. ISO 14289-1 section 7.15; ISO 14289-2 section 8.10.1; ISO
32000-2 Annex K; XFA 3.3's `config` packet.

## Context

Part 1 section 7.15 admits static XFA and refuses dynamic: "To determine whether a form is dynamic
XFA or not, a conforming reader shall locate the dynamicRender element and compare its value to
“required”; if they are equal, then the form shall be considered dynamic", its note placing the
element under `acrobat7`, `acrobat` and `config`. Part 2 section 8.10.1: "XFA forms (see ISO
32000-2:2020, Annex K) shall not be present" and "A Form structure element shall enclose at most
one widget annotation." None was read; veraPDF fails 7.15-t01-fail-a and 8.10.1-t02-fail-a.

## Decision

- `xfa_form::config::Config` reads `config/acrobat/acrobat7/dynamicRender` and answers
  `dynamic_render_required`; `pdf_model::xfa::config` reads the `config` packet alone, in either of
  §K.2's forms, so a form without a readable template is still judged. An unreadable `config` is
  recorded (`XFA_CONFIG_UNREADABLE`) and read as the defaults: the element cannot be located, and
  the section's test makes the form dynamic only where it can.
- Part 1: `Unmet::DynamicXfa`. Part 2: `Unmet::XfaPresent` where `xfa::stated` finds the resource
  (a `/NeedsRendering` without one is not an XFA form).
- Part 2: `Unmet::FormWidgets(n)` where a `Form` element (after the role map) holds more than one
  object reference to a `Widget` annotation among its children.

## Consequences

7.15-t01-fail-a and 8.10.1-t02-fail-a leave the list.
