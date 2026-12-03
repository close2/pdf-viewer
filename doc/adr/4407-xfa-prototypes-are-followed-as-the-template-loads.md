# 4407 — XFA prototypes are followed as the template loads

Session 2517. Status: **accepted**, built. Context: review 2489-Z06; XFA 3.3 pages 225–232
(*Prototypes*, Examples 6.1–6.13); A1607; ADR 4278.

## Context

Pages 225–232 let any template element take its attributes, content and children from another
element of its type by `use` or `usehref`, resolved when the Template DOM loads. `xfa-form` read
neither attribute, so a field whose `font` is Example 6.4's `#HELV-RED` was Courier, and a subform
whose varying `occur` is its prototype's left `Template::dynamic` answering "static", which the
redaction and the static half rely on.

## Decision

1. `template::prototype::resolve` runs first in `Template::read_noting` and answers the packet's
   tree with every reference it follows followed, so every reader after it (containers, box model,
   font, `occur`, defaults, captions) reads the element the template means. A template that refers
   to no prototype is the packet's own tree, borrowed; nothing is copied.
2. Followed: `usehref` before `use` (page 226), each `#` and an XML ID of the template packet, to
   exactly one element of the same type. Inherited (page 229): every attribute but `id`, `name`,
   `use`, `usehref` that the element does not state; content where its own is empty (page 230);
   children matched by type and ordinal (`traverse` by `operation` too, page 232), a matched pair
   resolved again (Example 6.11), the unmatched copied. A prototype is resolved before it is
   inherited from, so chains (Example 6.5) follow.
3. Not followed, each an `Unfollowed` with its reason (`Template::prototypes_unfollowed`): SOM
   expressions, URIs (external documents), an ID naming none, several, or another type, loops
   (Example 6.8), a chain past `MAX_CHAIN` (64) and copies past `MAX_COPIED` (the merge's node
   bound). An unfollowed reference on a container or an `occur` makes `dynamic()` answer, because
   what page 333 tests is then unknown.
4. **Two choices where the chapter is silent**: an element whose own reference fails still
   inherits from what its parent's prototype supplies by matching; the resolved children are the
   element's own in their order, then the inherited ones in the prototype's (Example 6.13's
   resolved DOM lists them so).
5. Copies are appended past the packet's elements, so every packet element keeps its index and a
   writer splicing at `Container::element` still finds it; ADR 4408 covers what that cannot.

## Consequences

The resolution is linear in the template plus its copies; a re-walk after a loop is bounded by the
copy and chain bounds. SOM-expression references stay declined by name; resolving them needs a SOM
evaluator over the template packet, which no slice owns yet.
