# Review 2496 — annotations, forms and appearances, audited for what a hostile document can make them do

2026-12-03. A read-only audit of `pdf-model`'s interactive-form and annotation layer: the field
tree, §12.7.4.1's inheritance, choice fields, variable text, popups and reply threads, FDF and
XFDF import, and the embedded-file and collection trees. It covers how `viewer-core` drives that
layer in the host. It audits main at `648acd3be` and was worked in the worktree
`pdf-viewer-audit`. Nothing was built or run. Each finding is evidence from reading the code, and
each names the failing test a fix round writes first.

Findings:
[`2496-annotations-forms-hostile-document-audit/findings.json`](2496-annotations-forms-hostile-document-audit/findings.json),
`2496-B01` to `B15`: 7 high, 6 medium, 2 low.

## The question

CLAUDE.md principle 3 asks for explicit memory and time budgets against pathological content.
This review reads the form and annotation layer the way a hostile document, or a hostile FDF or
XFDF file, would. It asks:

- are the field trees (`/Kids`, `/Parent`) walked with a depth bound and a visited set?
- are inherited attributes resolved without unbounded climbing or copying?
- is per-entry work over `/Annots`, `/Opt`, `/V` and `/Kids` bounded, and is any of it quadratic?
- is variable text bounded in lines, glyphs and fonts?
- is rich text bounded in depth and size?
- is FDF/XFDF import bounded per file?
- are name trees and number trees walked with bounds?
- is every refusal said by name?

Reviews 2490 to 2495 supply the trap: a budget that charges only one part of what it holds. Here
it shows up four ways:

- a count that charges named fields and leaves nameless nodes free (B02);
- a count that charges per call and not per file (B03);
- a bound on the number of objects that ignores what a reference can make one object stand for:
  one string named by many entries (B04, B05), or one name copied into every descendant (B01);
- a memo that saves the walk and then copies what it saved at every level (B07).

## What was read

**Read here, at the lines each finding cites:**

- `view/field_tree.rs` whole: `field_table`, `recover_omitted`, `omitted_root`, `named_root`,
  `ancestry`, `walk`, `widgets_under` and `qualified_name`.
- `inheritance.rs`: the module comment, READ_UP_THE_CHAIN, `is_local`, `Ancestors` and its
  Brent-method cycle check, `ancestors`, `ancestors_of`, `Lineages`, `Inherited::of`,
  `readable_above` and `stated_over`.
- `form.rs`: `fields`, `delegated_widgets`, `widgets_on`, `read`, `on_state`, `button_on_value`,
  `export`, `control`, `options`, `selected` and `inherited_number`.
- `appearance.rs`: `with_rewritten_options`, `list_box_options`, the rich-text branch above it,
  and `an_earlier_button_answers_to`.
- `variable_text.rs`: MAX_CODES, MIN_AUTO_SIZE, AUTO_SIZE_STEPS, `comb`, `comb_glyphs`,
  NAME_SEARCH_DEPTH, `stated_subset_names` and the subset-naming loop.
- `forms_data.rs`: every bound constant, `read_fields`, `options`, the template read,
  `match_to_document` and `match_fields`.
- `xfdf.rs`: the bounds, `read`, `characters`, `start`, `capture_element`, `attribute`,
  `opened`, `close` and `record`.
- `popup.rs`: `popups`, `thread_window` (MAX_THREAD) and `states_its_own_window`.
- `annotation_state.rs`: `states`, `replies`, `state_change` and `record`.
- `collection.rs`: `folders` and `folder` (a visited set, MAX_DEPTH and a budget).
- `attachment.rs`: the listing's carriers loop.
- `view/fields.rs`: `import_fields`, `import_matched` and `alternative_name`.
- `pdf-syntax`: `tree.rs`'s bounds (MAX_DEPTH 64 and a visited set in `descend` and `collect`).
  `Document::get`, `resolve` and `get_key`, and the `Object` and `Dictionary` representation.
- `viewer-core`: `interact::import`, `pointer.rs`'s `form_focus`, and `geometry.rs`'s
  `placed_fields`. The callers of `form::fields` and `popup::popups`.

**Two Sonnet passes.** This round's scratch holds the full lists:

- a census of prior findings over every review's `findings.json`, keyed on this layer's files and
  subjects (228 lines);
- a census of recursions and reference-following walks (19), input-sized allocations (24) and
  nested loops over document collections (20), across the files the brief names. Its calibration
  question (where `form.rs` walks `/Kids`) came back correct: it named the delegation to
  `view/field_tree.rs`. Its top five were re-read here:
  - `read_fields` and `selected` became B02 and B06;
  - `annotation_state` became B14;
  - the popup scans became B11;
  - the attachment listing is 2471-M06's and is not re-filed.

  Its radio runner-up (`appearance.rs:6119`) was re-read and is B10. Its `filing.rs`
  runner-up was read and is one linear walk per removal, so nothing was filed.

**Not read:**

- `aform/`, past the census's exclusion (2480 and 2487 audited the scripting side);
- `rich_text/layout.rs` and `rich_text/style.rs`, past MAX_CODES' uses. `rich_text/markup.rs`
  past its three bounds;
- `xfdf/annotations.rs`, past the census;
- `attachment/rich_media.rs` (2467 audited rich media);
- `appearance.rs`'s annotation subtypes other than widgets;
- `variable_text.rs`'s line breaking and auto-size search, past their constants;
- `view/markup.rs` (2471-M07);
- `submission.rs` (2148 and 2343 audited the export side).

## What holds

- **The document's field tree.** `walk` and `widgets_under` use an explicit stack and a visited
  set of references, so a `/Kids` cycle or DAG is walked once per object. B01 is about the name
  each node carries, not the walk.
- **`/Parent` cycles.** `Ancestors` stops a cycle with Brent's method in constant memory and
  reports it as `Ending::Cycle`. `form::read` and `field_text_value` refuse a cyclic field.
  ADR 2448's reading of §12.7.4.1 ("shall not limit the range of inheritance"), with no link
  bound and a memo per field, is sound. B07 is about what the memo copies.
- **Variable text.** One value is held to MAX_CODES = 16 384 codes and the cut is reported. The
  auto-size search is a fixed 20 halvings with a floor of one point. Comb cells come from a `u32`
  with no per-cell loop over `/MaxLen`.
- **Rich text.** Markup is capped at 64 KiB, depth 64 and 16 384 pieces. A popup's rich text has
  its own 64 KiB cap and 4096 breaks.
- **Reply threads.** `thread_window` is bounded at MAX_THREAD = 64 hops.
- **FDF carrying.** `carry` has a depth of 32, 4096 references and 16 MiB per entry. Embedded
  FDFs are held to 64 files, depth 8 and 16 MiB in total, over the whole nesting.
- **XFDF annotations.** These are bounded at depth 16 and 2^18 elements, with the cut owed.
  XFDF fields are bounded by MAX_FIELDS and MAX_FIELD_DEPTH on the named path, with the cut owed.
- **Name and number trees.** `pdf-syntax`'s `tree.rs` walks are bounded at depth 64 with a visited
  set by object number. Collection folders have a visited set, MAX_DEPTH and a folder budget.

## The findings, by what a hostile file buys

**One FDF file never finishes reading** (B02). Sixty-four nameless objects, each naming the next
twice in `/Kids`, make 2^64 calls, because the field count charges only named fields.

**One small file fills the machine** (B01, B03, B04, B05, B07). Each of these turns a reference
or a shared prefix into copies:

- a 4096-deep chain whose `/T` names one 64 KiB string builds about 512 GiB of field names, on
  every frame that lays controls;
- FDF templates sharing one `/Fields` ask for 2^40 fields, because the bound is per call;
- `/Opt` entries naming one 1 MiB string decode to 100 GiB per field, in an FDF file and in the
  document alike;
- an inherited inline array is copied once per level of a chain and held for the document's life.

**One form costs a quadratic or a cubic per frame** (B06, B08, B09, B10, B11):

- `selected` is cubic in `/V`, `/Opt` and `/I`;
- `/Parent` walks deep-copy a shared parent once per widget;
- the field table is rebuilt from nothing on every page, every frame and every focus change,
  walking every page's `/Annots`;
- a radio set scans its earlier kids per widget;
- popups are matched to windows by linear scan.

**One import multiplies** (B12, B13). XFDF value closing scans an unbounded element stack, and
FDF matching is a product of same-named fields and widgets, with every `Import` deep-cloned.

**Smaller** (B14, B15). Annotation states are quadratic in the reply chain, behind a public API no
host calls today. The comb pointer lookup is quadratic under MAX_CODES.

**Silent cuts** (in B03). FDF `read_fields` stops at both of its bounds without an `owed`
sentence, while XFDF's reader says the same cut out loud.

## Fix groups, in order

1. **G0-fdf-read** (B02, B03, B04, then B12, B13). One allowance per imported file, threaded
   through fields, templates and embedded files, charging every node visited and every byte
   decoded. A visited set on `/Kids`. An `owed` sentence at every cut. A carried innermost-field
   index in the XFDF reader, and a depth bound on its stack. Same-named fields collapsed before
   matching.
2. **G1-field-tree** (B01, B08, B09). Bound a qualified name's bytes with a typed refusal, or keep
   names as parent links. Walk `/Parent` without cloning dictionaries. Memoise the field table in
   `document.derived`, with a reverse map from widget to field.
3. **G3-choice-fields** (B05, B06). Bound `/Opt` and `/V` by count and by decoded bytes, with a
   report. Lay out only the rows a list box shows. Select through a map from label to indices
   and through sets.
4. **G2-inheritance** (B07). An `Arc` per resolved entry, so that a level copies pointers and
   not its parent's arrays. There is still no link bound, as ADR 2448 requires.
5. **G4-per-annotation-scans** (B10, B11, B14, B15). A first holder per radio state per draw, set
   and map lookups in `popups` and `states`, and a prefix count in `comb`.

Every group's first test goes into a new `crates/pdf-model/tests/hostile_forms.rs`, under a
counting global allocator and a processor-time bound, beside 2495's `hostile_functions.rs`.
B09's first test is in `viewer-core`, since what it measures is the host's call pattern.

## Not re-filed

These are adjacent and already filed:

- 2471-M06 (the attachment listing walks the whole EmbeddedFiles tree before its cap) and M07
  (imported `/NM` checks, quadratic);
- 2491-Q05 to Q07 (optional content's `/Order` and `/VE` walks), where `Document::get`'s deep
  clone is already named as the per-step cost;
- 2491-Q12 (direct resource entries cloned per lookup);
- 2487-H06 (the script bridge clones the annotation list per write);
- 2307-S15 (variable text decodes `/DR` fonts under default limits);
- 2321-W51 (LayoutFonts::KEPT = 16, whose fonts past the bound are re-read);
- 2332-M01, M04 to M06 and 2343-C01 to C07 (the behaviour of filled fields, list boxes and
  import);
- 2148-B08 (the empty parent name's PERIOD) and 2375-F04.

## Questions

None. Each bound is a work bound under principle 3, and the standard states no number at any of
these sites. §12.7.4.1's "shall not limit the range of inheritance" rules out a link bound, and no
fix here proposes one. B01's name-length bound is the one place a refusal meets a clause:
§12.7.4.2 defines the name by concatenation and states no length, so a bound on its bytes is ours
and is to be reported as a cut. The bound does not decide that the name is malformed.
