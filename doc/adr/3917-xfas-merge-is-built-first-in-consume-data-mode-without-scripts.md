# 3917 — XFA's merge is built first, in `consumeData` mode, with no script and its defaults read

Session 2304. Status: **accepted** and built in `crates/pdf-model/src/xfa/merge.rs`.
Context: `doc/todo/78` (the dynamic half, priced; section 4's order), ADR 2876 (the construction
accepted), ADR 2837 (the census), `doc/questions/A840` and `A1122` (start now, the merge and page
one's cost first), ADR 2396 (the static half's binding, whose readings this keeps).

## What is built

`pdf_model::xfa::FormDom::merge(template, datasets)` builds XFA 3.3's Form DOM from the template
and the data, and `xfa::merged(document)` does it for a document's resource in either of §K.2's
forms. Unlike `Resource::read`, it accepts a resource with no `datasets` packet: that is an empty
merge (page 172). `FormDom::from_xdp(bytes)` takes one XDP's bytes and is what the `xfa_merge` fuzz
target reaches. The rules built, each with a test in `merge.rs` that names its page:

| rule | pages |
|---|---|
| an empty merge makes `initial` instances; nested counts compound | 172, 339–340, 345–346 |
| with data: `min` instances at each place, then one per further match below `max`, each merged whole before the next is sought; data past `max` left unbound | 337, 341–344 |
| a subform binds a data group, a field a data value, a multiple-selection list a group | 181, 198 |
| same-named siblings pair in document order; a data node bound by name is not bound again | 185, 191, 200 |
| the direct match, then the ancestor match, nearer scopes first | 181–185 |
| transparent containers (nameless, `scope="none"`, `area`, `bind match="none"` subforms) are copied and bound to nothing | 193–194 |
| `none`, `global` (outside the record, shared, never consumed), `dataRef` (`$data.`, `$record.`, `$.`, a bare relative name, `[n]`, `[*]`; a node already bound only up to `min`) | 176, 199–200, 349 |
| a named exclusion group's short format leaves its fields unbound; the long format binds the fields | 196–197 |
| `subformSet`: `ordered` as a nameless subform, `choice` the first member in data order (the first member in an empty merge), `unordered` data order first | 349–353 |
| a data element is a group when it holds elements and no character data, unless `xfa:dataNode` says otherwise | 137–138, 150 |
| `presence` is carried as the template states it and decides nothing in the merge | 68 |

## The readings

**`occur`'s defaults.** The text gives two. Page 339 gives a missing attribute the default 1,
and page 786 gives `initial` a default of 1. Pages 263, 340, 341 and 357 say that `max` and
`initial` take the `min`'s value, and page 357's Example 9.17 (`<occur min="3"/>`, three instances)
is built on that. The majority is taken, since it is the one with a worked example. Page 338's prose
gives `<occur min="0"/>` a maximum of one, which this reading contradicts. An
attribute that is not the integer its grammar gives is noted as
`XFA_TEMPLATE_ATTRIBUTE_UNUSABLE` and read as absent. A `min` or `initial` below zero is such an
attribute, and so is a `max` below -1.

**`bind ref` without `match="dataRef"`.** Example 4.63 (page 200) writes `<bind ref="…"/>` with no
`match`, which page 176 makes `once`. The template is read as written. The test writes the `match`.

**The root** occurs once and binds the record, the first data group under `xfa:data`, whatever the
two are named (pages 182 and 340).

## What the merge declines out loud

These are recorded in `FormDom::declined`, never guessed:
- instances made for a container's *contents'* indirect matches (pages 341–347, Examples 9.6 and
  9.9). A repeatable container that is transparent, or that has an instance already unbound,
  stops at its `min` and its direct matches.
- a `dataRef` in grammar this merge does not follow (`..`, a `#class`, or a step with no name;
  page 199).

## Not run

No script runs in the merge, at any level. Page 388 runs `initialize` after it, and at the
reader's level `off` nothing runs at all (`doc/todo/78` section 5). `FormDom::unrun_initializers`
counts the instances whose template states an `initialize` event, for the window's sentence.
ADR 3919 records how a template whose `initialize` would set `presence` reads.

## Budgets

There is a node budget, `MAX_FORM_NODES` = 2¹⁸ (`TooLarge`, tested with two nested `initial` counts
of 100 000). The walk uses an explicit stack, and the template's depth is bounded by
`xml::MAX_DEPTH`. Each data group's children are indexed by name the first time the group is
searched, so a list of records costs one pass and not one pass per instance.
