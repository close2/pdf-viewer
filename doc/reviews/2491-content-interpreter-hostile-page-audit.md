# Review 2491 — the content interpreter, audited for what a hostile page can make it do

2026-12-03. This is a read-only audit of the content interpreter in `crates/pdf-model`:
`content.rs`, `content/`, `resource_walk.rs`, `page.rs` and `optional_content.rs`. It audits main
at `ae9ed96fa` and was worked in the worktree `pdf-viewer-audit`. Nothing was built or run. Each
finding is evidence from reading the code, and each names the failing test a fix round writes
first.

Findings:
[`2491-content-interpreter-hostile-page-audit/findings.json`](2491-content-interpreter-hostile-page-audit/findings.json),
`2491-Q01` to `Q12`: 6 high, 4 medium, 2 low.

## The question, and what the owner already decided

CLAUDE.md principle 3 asks for explicit memory and time budgets against pathological content.
The owner has already ruled on the time half for this crate. ADR 1809 says no count of operators
refuses a page. Time is the person's to stop: the confined worker is killed (ADR 0241), and no
deadline applies (ADR 0657). What bounds a run is the memory it keeps, `MAX_LIST_BYTES` (ADR
1810).

So this audit does not ask for an operator budget. It asks three narrower questions:

1. **Memory.** Does every route by which a page keeps memory reach that one bound, before the
   memory is spent?
2. **Charging.** Does the bound charge what was made, or only what is still standing when it
   looks? Review 2490's trap was a budget that charges only successful work. Here the same trap
   is a budget that charges only what survives to its check.
3. **Repeated work.** Does any walk do work a page controls without re-reading a stream?
   ADR 1809 section 4 still classes that as a defect.

## What was read

**Read here, at the lines each finding cites:**

- `content/run.rs`: `run`, `run_from`, the check, and the operand bound.
- `content/list_budget.rs`: the module, `MAX_LIST_BYTES`, `charge_painted`, `charge_copied`,
  `list_spent`, `abandoned` and `charge_gained`.
- `content.rs`: `MAX_STATE_DEPTH`, `MAX_OPERANDS`, `MAX_FORM_DEPTH`, `MAX_SOFT_MASK_DEPTH` and
  `GraphicsState`.
- `content/run/graphics.rs`: `q`/`Q`, path construction and painting.
- `content/path.rs`: `extend_subpath`.
- `content/text/show.rs`: the show loop.
- `content/text/paint.rs`: glyph fill and the text clip.
- `content/text/end_object.rs`.
- `content/run/marked_ops.rs` and `content/marked.rs`: `Marked`, and `shows_optional_content`.
- `content/transparency/soft_mask.rs`: `build_soft_mask`.
- `content/run/xobject_ops.rs`: inline images.
- `image.rs` and `image/cache.rs`: `MAX_SAMPLES` and `RASTER_BUDGET`.
- `content/text/readback.rs`: `settle_word_gaps`.
- `content/resources.rs`: the lookup.
- `optional_content.rs`: `visibility`, `membership`, `evaluate`, the gather walk and `/Order`.
- `view.rs`: `ViewState::of`.
- `crates/viewer-core/src/viewer/answers.rs`: `layers`.
- `crates/pdf-colour/src/colour/parsing.rs`: Indexed.
- ADRs 1809 and 1507/1810, and the comments of `MAX_FORM_DEPTH`.

**Three Sonnet passes. Their full lists are this round's scratch:**

- a census of prior findings over every review naming these files (113 findings);
- every recursion and every budget, with what each one charges;
- every allocation sized from page data and every loop over a page-controlled count.

A finding that rests on a census line and was not re-read here says so in its `source`.

**Not read:**

- `content/divide.rs` and `divide/pipeline.rs`, past their bounds;
- `content/transparency/*`, past the soft-mask entry;
- `content/pattern/*`, past the census's lines (tiling copies are charged before each copy, and
  the reach scan has `MAX_REACH_SCAN`);
- `content/markless.rs`, past its role in ADRs 4075 and 4076;
- `content/annotations.rs`;
- `content/colour.rs`;
- `page.rs`, past the census's lines;
- the shading meshes, which are charged by `mesh_bytes_held` (ADR 2546) and were not re-checked;
- the pdf-colour function sampler.

## What holds

**Recursion is bounded:**

- **One nesting counter for every kind of nested stream.** `MAX_FORM_DEPTH` is 64 and is asked
  in `run` itself. It covers forms, Type 3 glyphs, tiling cells, soft-mask groups, appearance
  streams and groups, so any mix of kinds is 64 frames.
- **Cycles end at that bound.** A cycle under any name ends there and is reported as
  `NestingCycle`. ADR 0793 declines identity refusal on purpose, and the bound is not filed
  again here.
- **Type 3 glyphs.** A description already running is refused on re-entry (ADR 1792).
- **Soft masks.** They carry a second bound of 4.

**The stacks are bounded in count:**

- `q` is capped at 256 per stream (2384-C01's off-by-one stays filed there).
- Operands are capped at 2^16 objects, inline dictionaries at depth 8.
- A `BT` inside a `BT` closes the first, so the two do not nest.

**What the list keeps is charged:**

- Tiling copies are charged before each copy, under `MAX_TILE_COPIES`.
- Painted paths are charged at the painting operator.
- Clips are charged from the table.
- The readback is charged, closed marked spans included.
- Presses and meshes join the same bound.

**The walks and the text state hold:**

- `resource_walk` keeps a visited set by reference.
- The page tree has an identity set on the path and a node cap.
- The image look-ahead keeps an `Arc::ptr_eq` visited set.
- `Tz`, `Tc`, `Tw` and `TL` are scalars: no loop or allocation scales with them.

**Not re-filed:**

- 2307-S04: the fan-out of forms that keep nothing is held by ADRs 4075, 4076 and 4077.
- 2317-C01: stack size on pool threads.
- 2391-Y01.
- 2327-H09: re-lexing forms.
- 2344-I10 and 2388-Y08.
- 2333-K03: the Indexed table's silences. Q10 is only its memory half.

## The findings, by what a hostile page buys

**The budget is asked too late, or asked about the wrong thing (Q01 to Q03, Q11).** The list
budget is asked every 64 operators, and it charges what is on the list's top level at that
moment. Its own module names two operators that can be the whole budget, and charges those two
in place. There are more:

- **Q01.** One `TJ` showing a gibibyte of codes.
- **Q02.** A path that is never painted, or painted only after it has grown to gigabytes, and a
  text object's clip accumulator.
- **Q03.** Commands drawn and then wrapped into a group or a soft mask before the next check,
  which are never charged at all.
- **Q11.** The dash array is charged from the state at the check, not from the strokes that
  cloned it.

**Memory that lives beside the list and that nothing charges (Q04, Q08, Q09, Q10):**

- **Q04.** Distinct decoded images. Each can be a gibibyte, and the list keeps every one of
  them.
- **Q08.** An open marked-content section, which copies its property list's strings.
- **Q09.** The `q` stack, which is bounded in count but clones dash arrays and colour tables
  by value.
- **Q10.** An Indexed table kept whole, as f32.

**Exponential walks over optional content (Q05 to Q07):**

- **Q05.** The `/Order` tree is expanded through a self-referencing array at **open, in the
  host**.
- **Q06.** The `/VE` gather walk on a one-object cycle, in the **host's** layer panel.
- **Q07.** Visibility is re-evaluated, with no memo, at every `BDC`.

These three are the most serious in kind. Two of them run where no kill can reach.

**Q12.** A direct resource entry is deep-cloned out at every lookup.

## Fix groups, in order

1. **G3-optional-content-walks** (Q05, Q06, then Q07). Q05 and Q06 hang the host from a
   two-object file, and the fixes are visited sets and one memo.
2. **G1-charge-where-made** (Q01, Q02, Q03, Q11). Charge a show string, a path's segments, a text
   clip and a wrapped run where they are made, not where a check finds them. One idea covers all
   four: a running count of what was pushed, not the list's current length.
3. **G2-resident-resources** (Q10, then Q09, Q08 and Q04 after A1715). Bound the Indexed table,
   share dash and table data through an `Arc`, bound the marked-content depth, and charge
   distinct rasters.
4. **G4-per-operator-copies** (Q12).

Every group's first test goes into `crates/pdf-model/tests/hostile_budgets.rs`. The optional
content tests go into `optional_content.rs`, because no other suite holds them.

## Question

**Q1715** asks how resident image rasters join the page's memory bound (Q04).
