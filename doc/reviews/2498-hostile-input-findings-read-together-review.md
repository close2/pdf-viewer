# Review 2498 — the hostile-input findings read together, and the constructions that retire them

2026-12-03. A read-only review of reviews 2490 to 2497 on main at `db05fd373`, worked in the
worktree `pdf-viewer-audit`. Nothing was built or run. It files no new defect where an audit
already filed one: its entries are **shapes**, each listing the findings it covers, and four
**cross-reading defects** that no single audit could see. Entries:
[`2498-hostile-input-findings-read-together-review/findings.json`](2498-hostile-input-findings-read-together-review/findings.json),
`2498-R01` to `R15`: eleven shapes (`R01` to `R11`) and four cross-reading defects (`R12` to `R15`).

## The question

Seven audits read seven layers for what a hostile file can make them do, and filed 85 findings, 38
of them high. Fix them one by one and the tree gains 85 local bounds, each with its own constant,
its own visited set or none, and its own idea of when to charge. That is CLAUDE.md principle 4's
failure in the making, and it would leave the shape to recur at the next site written. So this
review asks:

- which shapes recur, and how many findings each covers;
- where one construction would make a shape impossible rather than patched;
- which crate owns each construction, under the layer boundaries;
- what each closes by construction, and what stays a site fix;
- what each costs on page one (principle 2), to be measured when it is built;
- in which order fix rounds build the constructions and then retire the sites.

## What was read

- **The seven reviews whole, with their `findings.json`.** Review 2494 is not an audit; round 2494
  is the DCT worker's. The 85 summaries and code lines were read together. The prose of each
  review's fix groups and questions was read.
- **The earlier budget reviews they cite**: 2307, 2313, 2317 and 2327, at their finding lists.
- **The ADRs**: 1809 and 2448 whole; 3477's decision; 2588 (a resource dictionary shared, not
  copied, per page), as the tree's one answer so far to the largest shape.
- **The open questions** Q1711, Q1715, Q1719 and Q1720.
- **The code a construction would replace or extend**, re-read here:
  - `pdf-syntax`: `object.rs` (`Object`, `Dictionary`), `document/objects.rs` (`get`, the loading
    guard, `resolve`), `document.rs` (`derived`), `parser.rs` (`Limits`), `document/decoding.rs`
    (`decoded_under`) and `repair.rs` (`RepairClass`);
  - `pdf-model`: `content/list_budget.rs`, `content/text/paint.rs`, `resource_walk.rs`, `page.rs`'s
    `Walk` and `forms_data.rs`'s `Budget`;
  - `pdf-colour`'s function `Budget`, and `pdf-sandbox`'s `Allowance`.
- **Two greps**: one for every private walk and budget type, and one for a counting allocator.
  There is none.

**Not read:** the findings' code lines past the ones named above. Each finding's evidence is its
audit's, and this review does not re-verify it.

## The shapes

| entry | shape | findings | high |
|---|---|---|---|
| R04 | one value copied, decoded or parsed once per reference to it | 21 | 9 |
| R03 | a declared count or length acted on before its bound is asked | 14 | 4 |
| R01 | a reference walk bounded by depth alone, or by nothing | 12 | 8 |
| R05 | a budget charged at a check, only for survivors, or for the wrong thing | 9 | 8 |
| R08 | a linear search inside a loop over the same items | 8 | 1 |
| R02 | a crash class: a stack the file grows, or arithmetic that panics | 7 | 3 |
| R06 | a bound per call where the attack is per file | 4 | 1 |
| R07 | a fact of the document rebuilt per question | 3 | 1 |
| R09 | per-sample or per-cell evaluation with no price | 3 | 3 |
| R10 | a cut made silently, or reported as the wrong defect | 2 | 0 |
| R11 | no instrument reaches the bound | 2 | 0 |

Each finding is counted once, under its primary shape, so the column sums to 85. Many findings show
a second shape as well, and each entry's summary names them.

## The constructions

Nine are proposed. Seven are new types or APIs. R07's construction already exists. R02 and R08 have
none, because their findings are genuinely local.

**C1, shared values from the document** (`pdf-syntax`; R04). This one line explains the largest
shape: `Object::Array` is a `Vec`, `Dictionary` is a `BTreeMap`, and `Document::get` returns a
deep copy of its cache.

- `Dictionary` holds an `Arc` and copies on write in `insert` and `remove`. Its field is private,
  so no caller changes.
- The array variant holds `Arc<[Object]>`, which is a mechanical change at its construction sites.
- A stream's raw data becomes a view of the file.

ADR 2588 met the same cost for `/Resources` and answered it per walk. C1 answers it once, and keeps
2588's rule that sharing follows the reference. It closes N09, N12, B07, B08, D08 and Q12 outright,
and the copy halves of D04, D07 and D11. It does **not** close the six findings that decode a
shared string into owned text (B01, B04, B05, D06, U02, U03); those need C6.

**C2, one reference walk** (`pdf-syntax`; R01 and R12).
`pdf_syntax::walk::Walk` owns:

- a visited set (mode `Once`), or a path set with re-entry charged (mode `Paths`, the page tree's
  semantics under ADR 1496);
- a depth bound, kept as a stack guard;
- a node allowance charged on entry, before the object is resolved;
- an optional memo per object;
- an ending that is a C5 Cut.

It closes eleven of R01's twelve findings when their sites are ported. Seven of them run in the
host.

**C3, charge where the thing is made** (`pdf-render`, `pdf-model` and `pdf-syntax`; R05).

- The display list keeps a monotonic count of the bytes pushed. Wrapping a run into a Group never
  lowers it.
- The path builder counts segments as it pushes them.
- `ChainBudget` reports what it inflated on every exit, refused or not.

It closes N05, Q01, Q02's path half, Q03 and Q11. R14 fixes its unit for the text clip.

**C4, one resident account per confined interpretation** (`pdf-model`; R13). Its total is the
worker's ceiling less a stated headroom. Its lines are:

- the list;
- the distinct rasters, charged once each by `Arc` identity;
- the fonts' resident bytes;
- the colour tables;
- the state stacks.

`pdf-font` and `pdf-colour` report their sizes and never take the account, so no layer boundary
moves. It needs the owner first (Q1745).

**C5, a typed Cut on the repair channel** (`pdf-syntax`; R10). A `Cut` carries a static
`BoundClass` beside ADR 3477's `RepairClass`. Every C6 allowance and every C2 walk records one when
it runs out. The `truncated: bool` fields and the per-crate `owed` sentences move onto it as their
sites are touched. Whether cuts join 3477's channel and its gate is Q1746.

**C6, one allowance type, with its scope chosen per unit** (`pdf-syntax` owns the type; each crate
makes its own instances; R06). Each instance is scoped to the unit an attacker repeats:

- one imported FDF file;
- one document's wasted decodes (Q1711);
- one font program;
- one walk;
- one read's decoded text.

The two hand-made budgets in `forms_data.rs` and `function.rs` are the type's first instances.

**This review does not recommend the brief's example of one per-document allowance threaded
through every layer.** It has three costs:

- A plain per-document total refuses a large valid document over its life, which is Q1711's
  argument against its option 2.
- An allowance parameter on every reader couples crates that each have one responsibility
  (principle 4).
- A counter shared across rayon's threads is contention on the turn path (principle 2).

What recurs is the wrong scope, not the absence of one global object. The one place where a single
account is right is the confined worker, because its ceiling is one number. That account is C4.

**C7, read under the length the reader can use** (`pdf-syntax`, and a gate in
`tools/conformance`; R03).

- `decoded_under`, which exists today as `pub(super)`, becomes a public `decoded_up_to(stream,
  want)`.
- A gate lists every `with_capacity` and `vec![_; n]` in the reader crates beside the bound that
  sizes it. It takes the shape of A979's unsafe allowlist.

It closes L03, Y04 and Q10's read by construction. The gate makes the remaining reservation sites
visible, and it shrinks as they are fixed.

**C8, one hostile-shape harness** (`tools/conformance/test-support/`; R11). The seven reviews
propose ten new suites, five of them "under a counting global allocator", and the tree has no
counting allocator. The harness builds it once. It provides:

- a counting allocator that reports a test's peak;
- a processor-time bound;
- a child-process runner, so that an abort fails one test and not the test binary;
- builders for the four hostile shapes the findings keep using: a chain, a k-wide DAG, one value
  named by k references, and a declared count with no data behind it.

The fuzz workflow gains memory and time limits, and the builders' outputs as seeds.

**C9, one evaluation price** (`pdf-colour`; R09). `Function::evaluation_cost()` feeds one
tabulate-or-evaluate decision, which images (Y02) and function-based shadings (L04) share.

**R07's construction exists.** `Document::derived` (ADR 2448) is a memo per type and a function of
the bytes. D03, D09 and B09 use it at their sites.

## What reading together found

**R12, high: the host's reads have neither a stop nor a bound.** ADR 1809 retired the operator
count because time is the person's to stop. The mechanism it names is the confined worker, killed
when the person asks. Fifteen of the 85 findings run in the window's own process, from an open, a
frame, a turn, a focus change or an import. There is no stop to press there, so a resource bound
on those sites is not the count 1809 retired: it is the only bound there is. 2307-S01 filed the
confinement half. This is the time half, by site. That is **Q1743**.

**R13, high: the worker's address space is promised to more than one budget.**

- `MAX_LIST_BYTES` is half the worker "for what is alive beside the list".
- At least five uncharged residents can each fill that half alone: rasters, a raster's transient
  copy, font outlines and tables, the cloned state and Indexed tables, and a decode chain's
  transient.
- The open questions point two ways. Q1715's recommendation charges rasters to the list. Q1719's
  derives a second figure from the same worker.

Answered separately, they divide 4 GiB twice. **Q1745** asks for one answer.

**R14, medium: the glyph charge has to be in outline bytes.** A text clip copies each glyph's whole
transformed outline (`text/paint.rs:210`), and U05 lets one outline be about 10^5 segments. So the
"running count of what was pushed" that 2491 proposes for Q01 and Q02 admits a render-mode-7 TJ of
65 536 such glyphs uncharged. The painted glyph is not affected, because it shares the outline's
`Arc`.

**R15, low: the walk and the budget are reinvented per site.** The tree already holds many private
`Walk` and `Budget` types, and each audit's fix would add another. The count is a command, given in
the entry, not a figure in this review.

## Fix groups, in order

1. **F0-instrument-and-crashes**: C8, then R02's seven site fixes. Every later test needs the
   harness, and every R02 finding is a crash from bytes to kilobytes. N01's fix is where the guard
   already is, because the per-thread loading set's length is the load depth.
2. **F1-the-walk-and-the-cut**: C6's type, C5 and C2, built together. Then the host-side R01 sites
   are ported first (Q05, Q06, D01, B02, D02), after Q1743, and then the rest of R01, with U13 and
   L08 on the new channel.
3. **F2-shared-values**: C1. `Dictionary` comes first, measured on launch_path and turn_path before
   it merges. The array variant and the stream view follow, and then R04's copy sites are retired.
4. **F3-charge-where-made-and-read-under-length**: C3 with R14's unit, C7 and its gate, and C6
   instances for B03, U10 and N06 (after A1711). Then R03's and R06's sites.
5. **F4-resident-account**: C4 after Q1745. Then Q04, U05, U06, L02 and Q09 are charged to it.
6. **F5-memo-and-index**: R07 through `derived`, then R08's sites, in the order the host reaches
   them (B06 and B11 run every frame, U07 every CJK code).
7. **F6-evaluation-cost**: L01, then C9 for Y02 and L04.

Each group's first test goes into the suite its finding's audit named, built on C8.

## Questions

- **Q1743**: may a host-side read stop itself under a work allowance, given ADR 1809?
- **Q1744**: is a node allowance on the field tree's downward walk, and a qualified name kept as
  parent links, consistent with ADR 2448's unlimited range of inheritance?
- **Q1745**: is there one resident account per confined interpretation? This answers Q1715 and
  Q1719 together.
- **Q1746**: do resource cuts join ADR 3477's repair channel and its closing gate?
