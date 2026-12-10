# 6175 — A shared Private DICT and its Local Subr INDEX are written once

Session 2746. Status: **accepted** and **built**. Context: Adobe Technical Note #5176 (Table 23,
`Private` and `Subrs`); CLAUDE.md principle 3; review 2492 finding U15 (its output half); ADR 5654
(the reader keeps one copy of each), ADR 5930 (U15's scan half). Code:
`crates/pdf-font/src/embed/cff.rs` (`Privates`, `SharingSubrs`, `private_without_subrs`,
`font_dicts_with`). Test: `pdf-font` `embed::cff::tests::font_dicts_sharing_a_private_dict_are_written_sharing_one`.

## Context

A CID-keyed face's Font DICTs may name one Private DICT, and Private DICTs may locate one Local
Subr INDEX. The subset writer gave each kept Font DICT its own Private DICT and its own copy of
the INDEX, so up to 256 kept Font DICTs wrote a shared INDEX up to 256 times. Plant on the old
code: two Font DICTs naming one Private DICT read back from the subset as two Private DICTs.

## Decision

1. **Kept Font DICTs are grouped by the INDEX they locate**, by identity of what the reader holds
   (`Rc::ptr_eq`), and within a group by Private DICT.
2. **Each group writes each of its Private DICTs once and then its INDEX once**, stubbed against
   the union of what the group's glyphs reached. `Subrs` is an offset from the Private DICT's own
   start, so each DICT names the INDEX by its distance; every Font DICT names its group's DICT.

## Consequences

- A subset costs what the source's shared structures cost, not that times the Font DICTs.
- The name-keyed writer (`type1c.rs`) has one Private DICT and is unchanged.
