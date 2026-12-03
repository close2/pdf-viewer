# Review 2500 — the transform suite and the archive converter, audited for what a hostile input can make them do

2026-12-03. A read-only audit of `pdf-transform` (the verbs, the confined broker and the PDF/A
converter under `archive/`) and of `pdf-archive` (the validator the converter runs), read as a
hostile input file, or N of them for `merge`, would read them. It audits main at `54a5b3801`, and
was worked in the worktree `pdf-viewer-audit`. Nothing was built or run. Each finding is evidence
from reading the code, and each names the failing test a fix round writes first.

Findings:
[`2500-transform-and-archive-hostile-input-audit/findings.json`](2500-transform-and-archive-hostile-input-audit/findings.json),
`2500-W01` to `W18`: **18 findings: 10 high, 5 medium, 3 low.** Each is filed under one of review
2498's shapes, and its fix group is one of 2498's.

## The question

CLAUDE.md principle 3 asks for explicit memory and time budgets against pathological content. The
brief asked, under 2498's shapes:

- are the closure walks of merge, split, pages and update cycle-safe, bounded, and linear in
  references;
- is the page tree rebuilt without trusting `/Count` and `/Parent`;
- are optimise, linearise and redaction bounded per page, and does redaction still remove (A834);
- are the archive survey's walks and the remedies bounded per document;
- what runs unconfined, and is the person told; is every cut reported.

## Where the work runs

The command line runs every verb in `quorra-transform-worker` by default, under its address-space
ceiling, and says so aloud when `--in-process` (or Windows) takes the work into the person's
process (`bin/quorra-transform/route.rs:39-47`). That half holds.

**The window does not.** `viewer_host::archiving::convert` runs the whole PDF/A conversion, both
validations and the remedies, on a thread of the window's own process, with no stop, no word
that it is unconfined, and no guard against a second conversion (W01). So every converter and
validator site below runs in the person's own process when a window converts: W02, W03, W07 to
W10, W12 and W14. That is the review's main result, and Q1751 asks the owner whether the window
may use the worker the command line already uses.

## The findings

| id | severity | shape | one line |
|---|---|---|---|
| W01 | high | R12 | The window's archive conversion runs unconfined in its own process, unannounced, with no stop and no single-conversion guard, while the worker for the same plan exists. |
| W02 | high | R04, R07 | Every inherited-attribute reader deep-copies each ancestor (its `/Kids` included) per page and key: O(P^2) on a flat tree, in merge, split, pages, update, the converter and the validator; a direct inherited value is also copied onto every page. |
| W03 | high | R03 | Two parent-tree writers `resize` an array to the file's `/MCID`: one integer asks for over 100 GiB and aborts. |
| W04 | high | R03, R02 | The redaction's lattice-mesh reader allocates `with_capacity(/VerticesPerRow)` before reading a vertex. |
| W05 | high | R01 | The redaction's content walk re-enters a form at every `Do` with only a path stack: 2^64 interpretations from 64 small forms. |
| W06 | high | R01, R10 | `privatise`/`reaches` keep a path, not a visited set (exponential, with a new object per path), and the depth bound answers "reaches nothing", which carries the original by reference; `overlay::reaches` fails closed. |
| W07 | high | R01 | The converter's action-chain rebuild follows `/Next` arrays with a path set only, per site, and splices copies. |
| W08 | high | R01 | The converter's `/EmbeddedFiles` tree walk for removed files has no visited set: 2^64 from 64 nodes. |
| W09 | high | R01 | The validator's Separation `equivalent` and `/Order` walk are bounded by depth alone. |
| W10 | high | R04 | The validator opens and fully checks one embedded PDF once per file specification that names it, nested twice. |
| W11 | medium | R07, R08 | `split` re-reads the name trees, the field tree, the structure tree and the parent tree for every piece. |
| W12 | medium | R01 | The archive page-tree walk and `update::leaves_under` have no visited set, test the node cap only on entry, and copy every kid per visit. |
| W13 | medium | R10, R01 | `update`'s carry counts reference hops as depth and cuts valid chains to null silently, and it does not stop at other pages, so one link carries the whole incoming page tree. |
| W14 | medium | R08, R07 | The converter looks objects up in a Vec of every changed object, rescans the file per rekeyed CIDFont, and compares dictionaries linearly. |
| W15 | medium | R07 | The redaction re-reads a font's code map (a CMap parse) at every `Tf`, and interprets a Type 3 glyph per occurrence. |
| W16 | low | R08 | `pages` and `range` select with `Vec::contains` over the page list. |
| W17 | low | R10, R08 | `attachments` stops listing at 4 096 annotation files without saying so. |
| W18 | low | R04 | Merge's carry clones a dictionary at every nesting level whether or not anything is renamed. |

## What holds

- The command line's route: confined by default, the in-process route said aloud, the broker's
  open outputs capped (`OpenedSinks::MOST_OPEN` 256, after 2385-W06).
- Merge's closure walk: a work list with `Assembly::copied` as its visited set, stopping at pages
  and page-tree nodes, depth per value only.
- The archive's `children_not_held`, `restated_nodes`, the structure-tree walks (`Claims::gather`,
  `languages`, `untagged`), `transfer`'s budget, `fenced::reached_from`, `derived`'s import cap,
  the photograph's pixel budget shared across a document's pages, and the JPX transcode's sample
  budget with its codec in the sandbox worker.
- The redaction's form copies (`MAX_COPIES` 64), polygons, tiles, function nodes and samples, and
  `overlay::reaches`, which fails closed at its bound.
- The validator's content survey: a token budget per document, a stream cap reported as
  `stopped_short`, and nesting bounds.

## What was read

By me, at the lines each finding gives: `route.rs`, `confined.rs` (module, the serve loop's
request kinds), `merge.rs` (the walk, `assemble`, `build_page`, inheritance, destination renames,
field names), `split.rs` (`run`, inheritance, `carry_name_trees`, `carry_form`, `plan_structure`),
`pages.rs`, `update.rs` (`Carry`, `insert_pages`, `build_page`), `attachments.rs`
(`every_home`), `optimize.rs`'s module, `redact.rs` (`privatise`, `reaches`, slots, the MCID
resize), `redact/frames.rs`, `redact/forms.rs`, `redact/mesh.rs`, `redact/overlay.rs`,
`redact/text.rs`, `archive/page_tree.rs`, `archive/parent_tree.rs`, `archive/actions.rs`,
`archive/sites.rs` (inheritance, `holding`), `archive/rewrite.rs` (`walk`, `inherited`),
`archive/font_files*`, `archive/settle.rs`, `archive/transcode.rs`'s bounds; in `pdf-archive`,
`inherited_rectangle`, `equivalent`, `order_references` and `judge_specification`; and
`viewer-host`'s `archiving.rs` and `native_window.rs`'s conversion.

Three Sonnet censuses swept the rest: the archive converter's walks, the verbs' walks and decodes,
and the validator's walks and decodes. Their leads were re-read before filing, except where a
finding's `source` says a line came from a census.

Not read: `linearize.rs` beyond 2490-N13, `render.rs` and `images.rs` beyond the census (the page
pixel budget and the image sample budget are named there), `as_drawn.rs`, `appended_pages.rs`, the
font remedies' byte parsers, and the validator's metadata and font rows beyond the census.

Not re-filed: 2490-N06 (decompression per chain, not per document, which covers `optimize`'s
recompression and the converter's decodes), 2490-N08 and N13 (the serializer's unpruned closure,
the linearizer), 2474-G03, 2497-D10 (`Pages::every`), 2496's field `/Parent` copies, 2385-W02 and
W06, 2388-Y16, 2370-T02, 2335-J09, 2397-C06, and 2307-S01 (the viewer's own parsing, which W01 is
beside, not a repeat of).

## Fix groups, in 2498's order

1. **F0-instrument-and-crashes**: W03 and W04, each a crash from a few bytes.
2. **F1-the-walk-and-the-cut**: W01 after Q1751 (and Q1743), then the exponential walks W05 to
   W09, then W12, W13 and W17's cut.
3. **F2-shared-values**: W02's per-page copy of a direct inherited value, and W18.
4. **F5-memo-and-index**: W02's inheritance memo, W10, W11, W14, W15 and W16.

## Questions

- **Q1751**: may a window's PDF/A conversion run in `quorra-transform-worker`, and so be offered in
  the confined window too?
