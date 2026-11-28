# 3925 — An element a page's copy of a shared form partly lost is split from the producer's

Session 2306. Status: **accepted**. Supersedes ADR 3862's decision. Context: `doc/questions/A1111`
(the owner, 2026-11-28: "split"), `doc/questions/A834` (remove, never cover), ADRs 1196, 1363,
3725, 3811, 3846, 3849, 3861; ISO 32000-2 §12.5.6.23, §14.7.2 (Table 355), §14.7.5.2, §14.7.5.4,
§14.9.3, §14.9.4.

## Context

A tagged form two pages draw, redacted on one, is written as the producer's form for the other
page and a copy for the redacted one (ADR 1196), the copy keyed in the parent tree of its own
(ADRs 3846, 3849). ADR 3862 restated the element of a sequence the copy partly lost without
`/Alt`, `/ActualText` and `/E`, so the page the user did not redact lost its description. The
owner chose the split (A1111).

## The probe

The two-page fixture of `crates/pdf-transform/tests/redact.rs`'s `a_tagged_form_on_pages`, before
the change: the element lost `/ActualText`, `/Alt`, `/E` and `/T`, kept `/ID`, and gained a
reference to the copy; the copy's entry named the producer's element.

## Decision

- **Where.** The element, with every element below it, has only marked-content references to
  sequences of forms a reached copy copies (§14.7.5.2), and every sequence the removal reached is
  in a copy with a parent-tree entry of its own. Anywhere else it is restated whole, as ADR 3725
  has it: a sequence of a page's own content or an annotation (the page still finds the element
  through its own entry), a form edited in its own place, a copy that took the original's place
  (ADR 3861), a parent tree too large to extend (ADR 3846).
- **The producer's element** and the elements below it are kept as written, descriptions and
  `/ID` included; they name the producer's form, which other pages draw whole. A copy that holds
  their sequences unreached is still named to them (ADR 3846).
- **The new element** follows the producer's in its parent's `/K`, made from it without `/ID`,
  `/K`, `/Pg`, and, where the removal reached any of its content, without `/Alt`, `/ActualText`,
  `/E`, `/Phoneme` and `/T`. Its `/K` names each reached copy's sequences in the producer's order;
  a kid element with content in those copies is mirrored under it the same way, because a kid's
  sequence found under the producer's element would reach that element's `/ActualText` (Table 355
  makes it "an exact replacement for the content enclosed by the structure element and its
  children", §14.9.4). A mirror the removal reached nothing of keeps its own descriptions. One new element
  serves every reached copy, as one element may name content on several pages.
- **The copies' entries** name the new elements under those `/MCID`s (§14.7.5.4); a sequence a
  copy lost whole stays `null` (ADR 3846).
- **The parent** and every ancestor lose their descriptions, which cover the new element's content
  too. Splitting the ancestor chain as well would keep them for the untouched page; that further
  rewrite of the producer's structure is not made.
- Where every reached copy took the subtree's sequences whole, nothing is split and the producer's
  element stands: no copy holds its content.
- The new elements are named, before the output is numbered, by numbers the source does not use
  (`XrefTable::next_object_number` upward); `Assembly::replace` maps each to its slot, so the
  parent's `/K` and the copies' entries are written in the source's numbering like everything
  else restated. A copy's reference is written where the new element's `/K` holds `null`, once
  the copy has a slot (`Restated::filled`).

## Consequences

`crates/pdf-transform/src/redact/traces/split.rs`. Six tests in `tests/redact.rs` hold it: flat,
nested, written directly in the parent, an element with a child, three pages with two redacted,
and the whole-loss case (`an_element_a_copy_lost_whole_is_kept_where_another_page_draws_the_form_whole`,
renamed from ADR 3862's test). `a_placement_copy_is_given_a_parent_tree_entry_of_its_own` now
expects the producer's `/ActualText` kept: the copy lost the sequence whole and the other
placement draws it. The diligence warning (ADR 3725) names the kept description, which the reader
may still redact.
