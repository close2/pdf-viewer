# 2505 — Every operation of ours, audited for what it does to a PDF/UA document

Round 2505 was read-only, on main at `2c65b786d`, and worked in the worktree `pdf-viewer-lane3`. No
`cargo` command ran (brief section 1). It is step 1 of `doc/todo/81`'s section 4. The findings are in
[`2505-pdf-ua-through-our-operations-audit/findings.json`](2505-pdf-ua-through-our-operations-audit/findings.json),
in 2370's schema (2038's, with a severity, a failing test and a fix group). Each finding gives its
file and line, the clause, the evidence, the failing test a fix round writes first, and the fix
group. Quotations from ISO 14289-1 and -2 in the findings are verbatim from `doc/md/`.

## The one fact everything else follows from

**No crate reads or writes the PDF/UA identification.** `grep -rn -i pdfuaid --include=*.rs crates
tools` finds nothing. The same grep for `pdfaid` finds five files in `pdf-archive`, so the grep can
see an identification schema where code uses one. Whether an output claims PDF/UA therefore depends
only on what each writer does with the catalog's `/Metadata`:

| writer | `/Metadata` | the claim |
|---|---|---|
| `split`, `merge`, `pages` (on `merge::write`) | not carried (`NOT_CARRIED`) | always dropped, and the loss is not named as PDF/UA (P11) |
| `update` (Insert, Replace, Delete, SetInformation), `attachments --attach/--to-page/--remove` | the source's bytes, then the update | always kept (P03 to P06) |
| the viewer's save and its fresh copy | as above | always kept (P02) |
| `redact` | catalog packet kept (only page and form packets go) | always kept (P07, P08) |
| `optimize`, lossy image pass included | kept | kept, and still met |
| `archive` | edited in place | pdfuaid crosses into the PDF/A output (P09, P10) |

No writer asks whether its output still meets the part the input claimed (P01). doc/todo/81 rules
out an output that still claims PDF/UA but no longer meets it. Today only `optimize` keeps the claim
and is known to keep its promise.

## What holds

- **`optimize`**: the reachability pass keeps everything the structure tree reaches. The lossy
  image pass copies every key of an image's dictionary except the filter and length
  (`optimize_images.rs:203-209`), so `/StructParent` survives, and `/Alt`, `/ActualText` and `/E`
  live on structure elements, which it does not touch. veraPDF ua1 passes the output of the sample
  that passes.
- **Encryption, 14289-1 7.16**: every writer that encrypts sets Table 22's bit 10. `Access::RESERVED`
  is `0xFFFF_F2C0` (`pdf-syntax/src/serialize.rs`), and the CLI, the viewer's revision 6 copy and
  the carried handler all keep it.
- **The structure carry of `split` and `merge`**: keys, `/RoleMap`, `/ClassMap`, `/IDTree` refusal,
  and the Annex L wrapper for two PDF 2.0 `Document`s (14289-2 §8.2.5.2's single root), as 2370
  found. Its open findings (T01 to T13) still stand and are not filed again.
- **The archive's appended page in a tagged document** is tagged (`P` in a `Part`, parent-tree
  entries), and the marks it relocates are artifacts.

## Findings

| id | severity | finding |
|---|---|---|
| P01 | high | No writer has a place to decide the PDF/UA claim: rewriting verbs always drop it, every other writer always keeps it. |
| P02 | high | The viewer's save adds annotations outside the structure tree, with no `/Tabs`, and keeps the claim. |
| P03 | high | `attachments --to-page` does the same. veraPDF ua1 fails 7.18.1 tests 1 and 2 on the output. |
| P04 | high | `attachments --attach` without `--description` writes no `/Desc`. This breaks §7.11.3 Table 43 and 14289-2 §8.14.1, and veraPDF ua2 fails 8.14.1. The viewer's path does not have this defect. |
| P05 | high | `SetInformation` with Title null removes `dc:title` and leaves `pdfuaid`. |
| P06 | high | `InsertPages`/`ReplacePage` leave the carried pages' marked content outside the tree while the holder keeps the claim. |
| P07 | high | Redaction's `/RO` overlay is drawn untagged. It should be an artifact of subtype `Redaction`. |
| P08 | high | Redaction strips `/Alt` from a Figure, which is right for the leak, and keeps the claim, which is wrong. |
| P09 | high | The archive's photographed page is drawn untagged, and the PDF/UA claim crosses into the PDF/A output. |
| P10 | medium | The archive's annotation removals leave the `OBJR`s that name the removed annotations. |
| P11 | medium | `split`/`merge`/`pages` drop the packet and the title even for a rotation. The warning points at source code and does not name PDF/UA. veraPDF fails 7.1 test 8 only. |
| P12 | medium | `merge`'s first-wins `/Lang` declares the second source's pages in the first source's language. |
| P13 | low | `merge` can join a strongly structured source with a weakly structured one (14289-1 §7.4.4). This matters once P11 carries the claim. |
| P14 | low | The duplicate page from `pages --insert` keeps its MCIDs outside the tree. This matters once P11 carries the claim. |

## Operations, against doc/todo/81 section 2

- **Identification**: P01, P05, P09, P11.
- **Tree and parent tree**: P02, P03, P06, P10, P14. Other cases are 2370-T01 to T13, 2335-J05 and J07.
- **`/IDTree`, `/RoleMap`, namespaces, single `Document` root**: hold for `merge` (2370-T03 and T08
  stand).
- **Headings**: P13.
- **Removal**: P06, P08, P10. Other cases are 2370-T05 and T06.
- **`/Alt`, `/ActualText`, `/E` through the image pass and the optimiser**: hold. Redaction strips
  them on purpose (P08).
- **`/Lang`**: P12.
- **`dc:title`, `/DisplayDocTitle`**: P05, P11.
- **`/Tabs`, annotations and widgets in the tree**: P02, P03.
- **`/AF`**: element-level `/AF` crosses with the elements. The catalog's `/AF` is not carried by
  `split` or `merge`, by argued choice (`split.rs` `NOT_CARRIED`). Nothing new is filed.
- **The Windows print tool (RFC 0017)**: not on main at this branch point (round 2504 is writing
  it). Not audited.

## Evidence, and its limits

veraPDF 1.30's ua1 and ua2 profiles are evidence about our reading, never the definition. They were
run on two of veraPDF's own passing corpus files (CC BY 4.0) and on what the post-merge build's
`quorra-transform` made of them: `pages --rotate`, `attachments --attach`, `--to-page` and
`optimize`. That binary is the post-merge train's build of a recent main, not this branch point. The
results are in each finding. Redaction, the viewer's save, `update` and the archive were read, not
run.

**PDF/UA samples.** Local copies are under the scratch disk's `pdfua-samples`, never committed:

- veraPDF-corpus `PDF_UA-1` and `PDF_UA-2` (github.com/veraPDF/veraPDF-corpus, CC BY 4.0 per its
  README). It holds 297 and 138 files, 141 and 54 of them named `pass`.
- The PDF Association's techniques-for-accessible-pdf (github.com/pdf-association/techniques-for-accessible-pdf,
  CC BY 4.0 per its LICENSE). It holds 82 files.
- The PDF Association's PDF/UA Reference Suite (pdfa.org) refused the download (HTTP 403), so its
  licence is unread. Q1766 asks.
- Every file found is one or two pages long. No PDF/UA-2 file with a widget was found.

## Fix groups, in order

1. **G1-ua-identification** (P01). The reader of `pdfuaid` and the one seam every writer consults.
   Every other group's remedy depends on it, and doc/todo/81 section 3's gate is its failing test.
2. **G2-in-place-annotations** (P02, P03). One `pdf-model` function that files an added annotation
   into a tagged tree.
3. **G3-in-place-entries** (P04, P05, P06). P04 is a one-line fix and could be taken alone at once.
4. **G4-redaction** (P07, P08). The answer to Q1767 decides P08.
5. **G5-archive** (P09, P10).
6. **G6-rewrite-carry** (P11 to P14).

This order departs from doc/todo/81 section 4, which says "merge and split first". `split`, `merge`
and `pages` are the only writers that never leave a false claim today, because they drop the
identification. Every high finding is in a writer that keeps the claim. G6 adds carrying the claim
to the rewriting verbs, and it is safe only once G1 exists.

## Overlaps, and what was not filed

- **Not filed again**: 2370-T01 to T13; 2335-J05 and J07; 2324-D13. Each of them also leaves the
  claim standing, and P01 covers that consequence.
- **Not read**: the GoTo `/SD` structure destinations through `split` and `merge` (14289-2 §8.8);
  `attachments --remove` against an element's `/AF`; the form-fill path's widget appearances, beyond
  confirming that the save touches no structure; the archive's `pdf_archive` predefined-schema table.
  That table decides whether an undescribed `pdfuaid` is described or cut when the target is PDF/A-1.
