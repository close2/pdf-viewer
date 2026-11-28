# 2335 — The document-assembly suite audited against what it writes

Round 2335 was read-only, on main at `6efcad871`, and worked in the worktree `pdf-viewer-audit5`.
No `cargo` command ran (brief section 1). The findings are in
[`2335-assembly-suite-audit/findings.json`](2335-assembly-suite-audit/findings.json), in 2307's
schema, which is 2038's with a severity, a failing test and a fix group added. Each finding gives
its file and line, the clause or principle, the evidence, the failing test a fix round writes
first, and the fix group.

## What was audited

The audit covered the verbs that write a whole file, and the writer under them.

- `split.rs`: the closure, the catalog lists, navigation and the loss report.
- `merge.rs`: the page carry, the field walk and collision check, `/AcroForm`'s reconciliation,
  signatures, the catalog, and the destination renames.
- `pages.rs`: rotation and the widget refusal.
- `optimize.rs`: reachability, and the recompressor in `pdf_syntax::serialize`.
- `update.rs`: `InsertPages` and `DeletePage`.
- `structure.rs` and its submodules: `/RoleMap`, `/ClassMap`, `/IDTree` and `/MarkInfo`.
- `pdf_syntax::serialize`: the header, the body, the xref table, the trailer and `/ID`.
- `pdf_syntax::linearize`: its module design, `/T`, the `/ID` and the bead walk.
- `pdf_syntax::write`: the incremental `/ID`.

The clauses were read in `doc/md/` at §7.5.4, §7.5.5, Table 29, §12.3.2.4, §12.6.4.8 Table 210,
Table 224, Table 225, §12.7.4.2, §14.4 and Table 359.

## What holds

- **§7.7.3.4's four inheritable attributes are flattened** by `split`, `merge`/`pages`, `update`
  and the linearizer, each from the nearest ancestor and only where the page omits the entry.
- **References that leave a piece are §7.3.10's null, counted and warned**. Outline items are
  pruned to those that land, labels are recomputed one entry per page, and named destinations are
  subset to those that resolve.
- **The merge's §7.9.6 name trees rename on collision**. The renames are rewritten in `/Dest` and
  `/GoTo` `/D` wherever a carried object states them.
- **§14.7 carries both ends of the parent-tree index**. `/Marked` is a conjunction, `/IDTree`
  collisions are refused by name, and multiple PDF 2.0 `Document` roots are wrapped as Annex L
  requires.
- **The serializer's file structure is sound**: twenty-byte entries, one subsection from 0, a
  65535 free head, the catalog outside object streams when encrypted, and the version raised to
  1.5 where object streams force a cross-reference stream.
- **Recompression stops at image codecs and decodes nothing it cannot put back**. `optimize`
  dedupes nothing, so it cannot dedupe by guess.
- **The linearizer's Table F.1 `/T`** is the whitespace before the first entry. The fixed-point
  layout patches nothing after the write.
- **No verb invents marks.** `split`, `merge`, `pages`, `optimize` and `update` write producers'
  content streams byte for byte or recompressed. The only dictionaries they synthesise are the
  catalog, the page-tree node, outline and label structure, and the `/ID`. J04's fix constructs
  appearances under §12.7.4.3, the sanction `variable_text.rs` already has.

## The findings

| id | severity | one line |
|---|---|---|
| J01 | high | Every field of a source crosses into every piece, values included, whatever pages were taken; `optimize` does not prune them as ADR 0818 assumed. |
| J02 | high | `split` and `optimize` keep signature `/V` whose `/ByteRange` names unrelated bytes; `merge` and `pages` strip it. |
| J03 | medium | Catalog keys in neither list (`/OpenAction` in split, `/AA`, `/URI`, `/AF`, `/Extensions`, `/NeedsRendering`, `/DSS`, `/PieceInfo`) are dropped without a word. |
| J04 | medium | `merge` unions `/NeedAppearances`, which asks readers to redraw every other source's fields. |
| J05 | medium | `update` strips a carried page's `/StructParents` but not an annotation's or XObject's `/StructParent`. |
| J06 | medium | `update` carries name-string destinations into the holder's namespace: a shared name jumps to the holder's page. |
| J07 | medium | `update`'s `DeletePage` nulls links, outline items, `/Pg` and leaves fields with no widget, and reports none of it. |
| J08 | medium | The serializer and linearizer never keep the source's permanent `/ID[0]`. `archive/decision.rs` states that they do. |
| J09 | low | Field names are compared as raw bytes, so one name in two text-string encodings escapes the collision check. |
| J10 | low | `/SigFlags` bit 2 survives a merge that removed every signature. |
| J11 | low | `merge`'s first-wins `/Lang` and `/ViewerPreferences` drop the other sources' values silently. |
| J12 | low | `split` reports dropped attachments and scripts only inside one name-tree count. |

## Fix groups, in order

1. **G1-form-subset** (J01, J04, J09): prune fields to the widgets carried, construct appearances
   instead of unioning the flag, and decode names. Q1227 asks whether pruning is the reading.
2. **G2-signatures-on-rewrite** (J02, J10): one helper for every whole-file verb.
3. **G4-update-in-place** (J05, J06, J07).
4. **G3-report-every-loss** (J03, J11, J12): warn about catalog keys by difference.
5. **G5-file-structure** (J08).

## Not re-filed

- 2315-E09: `merge`'s discarded `reserve` error.
- 2308-T05: qpdf as a gate.
- 2311-T06: linearize tests that pass on refusal.
- 2324's redaction findings.

## What was not read

- The linearizer's hint-table packing (Tables F.3 to F.12). That module's design rests on
  `doc/questions/A131` and ADRs 1293, 1309, 1328 and 1337, and only `/T`, `/ID` and the bead walk
  were checked against Annex F.
- The archive converter's writer beyond the `/ID` sentence.
- `attachments.rs`.
- The merge outline builder, beyond its use of the renames.
- No output was produced or checked by another reader. Every finding is from the code and the
  clauses.
