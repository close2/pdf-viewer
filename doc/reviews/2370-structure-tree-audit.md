# 2370 — Tagged structure and its writers audited against §14.7, §14.8 and Annex L

Round 2370 was read-only, on main at `1770b6cff`, and worked in the worktree `pdf-viewer-audit6`.
No `cargo` command ran (brief section 1). The findings are in
[`2370-structure-tree-audit/findings.json`](2370-structure-tree-audit/findings.json), in 2335's
schema: 2038's, with a severity, a failing test and a fix group added. Each finding gives its file
and line, the clause, the evidence, the failing test a fix round writes first, and the fix group.

## What was audited

- **Reading.** `pdf_model::structure`'s `ParentTree::for_page`, `Tree::children` and `Tree::child`
  (the four `/K` kinds and `/Pg` precedence), `structure/roles.rs` (the `/RoleMap` and `/RoleMapNS`
  walk, cycles, standard-type resolution), `structure/owners.rs`'s `elements_on_page` and
  `element_by_id`, and `content/marked.rs`'s `enter_stream_structure`.
- **Writing.** `pdf-transform`'s `structure` carry, used by `split`, `merge` and `pages`
  (`hierarchy`, `keys`, `reconcile`, `wrapper`, `write`, `report`). Also `split`'s and `merge`'s
  closure re-keying, `merge`'s duplicated-page annotations, and `update`'s `InsertPages` and
  `DeletePage`. In redaction: the removed annotations, `traces` (the `OBJR` branch) and
  `traces/split.rs`'s `/ID`. In the archive conversion: `tagged.rs` (the appended `Part`) and the
  headers of `parent_tree.rs` and `fonts/untagged.rs`.
- **The oracle.** `tests/support/mod.rs`'s `check_structure`.
- **Clauses read in `doc/md/`.** §14.7.3, §14.7.5.2 to §14.7.5.4 with Tables 355, 357, 358 and 359,
  Table 93's `/StructParents`, Table 384's `/Headers`, Annex L's text and Table L.1, the head of
  Table L.2, and ISO 14289-2 §8.2.5.2.

## What holds

- **Both ends of the page index move together.** Page arrays keep their length and order. Members
  are mapped to the kept elements and nulls are counted. Object keys are written only where the
  entry names a kept element (ADR 0831).
- **`/Pg` follows the standard.** An `MCR`'s or `OBJR`'s own `/Pg` takes precedence over its
  element's, and nothing is inherited from ancestors. The reader (`Tree::child`) and the carry
  (`hierarchy.rs:230-243`) agree, and both match Tables 355, 357 and 358.
- **Role mapping.** The walk follows `/RoleMap` past standard names, as §14.7.3's `shall` says.
  It moves to `/RoleMapNS` for an element in an explicit namespace, follows array targets into
  other namespaces, and stops a circle at the first standard type, which is NOTE 2's stop.
- **The reader switches parent tree on entering a form** that states `/StructParents`, memoised
  by the form's object. `elements_on_page`'s `None` falls back to the whole-tree walk, so it is
  never an empty answer.
- **`/IDTree` and `/Ref`.** Both are rebuilt from kept elements only. A collision between two
  sources is refused by name. Redaction's element split withholds `/ID` from the new element.
- **Annex L checking.** No reader enforces it, and the ledger row says so on purpose: a malformed
  nesting is still content to be read. The writers are the ones Annex L binds. T03 and T04 are
  where they miss the root.

## Findings

| id | severity | finding |
|---|---|---|
| T01 | high | A form XObject's `/StructParents` crosses `split`, `merge`, `pages` and `InsertPages` unrenumbered, so it names another page's array or nothing. |
| T02 | medium | A duplicated page's annotation copies keep the source's `/StructParent`. |
| T03 | medium | `merge` with mixed sources leaves the root with more than one child, and the wrapper reorders the root's `/K` against page order. |
| T04 | medium | The archive's appended `Part` becomes a second root child beside a PDF 2.0 `Document`, which breaks ISO 14289-2 §8.2.5.2. |
| T05 | medium | Redaction keeps an `OBJR` whose `/Obj` names the null object it wrote for a removed annotation. |
| T06 | medium | `DeletePage` leaves the structure tree describing the deleted page, with integer content items whose `/Pg` is now null. |
| T07 | medium | `split` drops a table's header cells and keeps the `/Headers` strings that name them. |
| T08 | medium | On a `/RoleMap` collision the first source wins, retyping the second source's elements. A rename, as `/ClassMap` gets, is available. |
| T09 | low | A direct (inline) element is dropped with its subtree, and the warning gives "reaching no page" as the reason. |
| T10 | low | The archive's appended `P` and `Part` are subject to a producer's `/RoleMap` of standard names. |
| T11 | low | A form with no `/StructParents` has its MCIDs looked up in the page's array. |
| T12 | low | `check_structure` checks one direction only. T01, T02, T05 and T07 all pass it. |
| T13 | low | A page key is handed out where the source tree has no entry under it. ADR 0831's rule is applied to object keys and not to page keys. |

## Fix groups, in order

1. **G1-carry-keys** (T12 first, then T01, T02, T13, T09). The parent-tree keys that the carry
   misses. T12's checker extension is the failing test for the others.
2. **G2-annex-l-root** (T03, T04, T10). One root child, in page order, for every writer that adds
   to a tagged root.
3. **G5-carry-attributes** (T07, T08). What crosses inside elements: identifiers named by
   attributes, and the role map. T08 changes a recorded decision (ADR 0821), so its fix round
   writes the superseding ADR.
4. **G3-redaction-structure** (T05).
5. **G4-update-in-place** (T06). Shares a group with 2335-J05 and J07, and should be taken with
   them.
6. **G6-reader** (T11).

## Overlaps, and what was not filed

- 2335-J05 (`InsertPages` keeps `/StructParent`) is not filed again. T01 names the plural key on
  forms, which J05 does not cover, at the same site. 2335-J07 counts `DeletePage`'s nulls, and T06
  asks for the pruning.
- 2324-D13 (attribute objects not read by redaction), 2325-Y12 (MathML is foreign), 2038-B03 and
  2038-B04 (reader bounds), and 2229-B01 and 2229-D01 (form `OBJR` content) still stand and are not
  filed again.
- **Not filed, as deliberate and argued.** `merge` refuses a duplicate `/ID` across sources, which
  includes merging a tagged file with itself (`structure.rs:57-64`). The redaction-photographed
  page's emptied elements are kept, as a counted loss (`fonts/untagged.rs`).
- **Noticed outside scope.** `structure/owners.rs:26-29` carries history ("This line used to
  say …") that the comment rule forbids. It belongs to a teaching or docs round.
- **Not read.** `structure/attributes.rs`, `inline.rs`, `tables.rs` and `logical.rs` (reading
  order and attributes, which 2325 covered). `archive/parent_tree.rs` beyond its header, the
  `pdf-archive` validator's logical-structure rows (2341's), and the rest of Table L.2's rows.
