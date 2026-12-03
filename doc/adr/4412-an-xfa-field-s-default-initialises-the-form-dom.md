# 4412 — An XFA field's default initialises the Form DOM

Session 2517. Status: **accepted**, built. Context: review 2489-Z05, Z13; XFA 3.3 pages 172, 180,
182.

## Context

Page 182 lets the template give a field a default value that initialises it wherever the data
does not fill it. `Container` read the `value`'s content type and not its content, so an unbound
field, and every field of an empty merge, carried nothing, and the layout drew it empty.

## Decision

1. `Container::default` holds the content of the `value`'s element, rich text excepted; the merge
   gives a field node with no bound data that default. A bound data value's content outranks it
   (page 180).
2. `FormDom::node` answers a `NodeView` (template, parent, children, instance, match, presence,
   value), so the Form DOM index a layout node carries is readable by a host (Z13's first half;
   the page's `medium` was read already).

## Consequences

Only the layout and `outline()` read a form node's value today. A data value that is present and
empty counts as filling the field; page 182's "does not fill" is read as "binds no data".
