# Review 2492 — the font layer, audited for what a hostile font program can make it do

2026-12-03. A read-only audit of `crates/pdf-font`, of how `pdf-model` keeps the fonts it loads,
and of `skrifa` and `read-fonts` where they parse font bytes for it. It audits main at `2afeea1f9`
and was worked in the worktree `pdf-viewer-audit`. Nothing was built or run. Each finding is
evidence from reading the code, and each names the failing test a fix round writes first.

Findings:
[`2492-font-layer-hostile-program-audit/findings.json`](2492-font-layer-hostile-program-audit/findings.json),
`2492-U01` to `U16`: 6 high, 5 medium, 5 low.

## The question

CLAUDE.md principle 3 asks for explicit memory and time budgets against pathological content, and
principle 2 puts font loading on the page-one path. This review reads the crate the way a hostile
font program and a hostile CMap would. It asks:

- is every offset, length and count checked before it is used?
- are charstring walks bounded in operators, stack, subroutine depth and hints, and is every
  recursion bounded?
- are eexec and CFF INDEX sizes bounded before allocation?
- are /UseCMap chains bounded, with cycles detected, and range counts capped?
- is /ToUnicode bounded in count *and* in output length?
- is the font cache bounded in bytes, not entries, and keyed by something a document cannot
  collide?
- is every refusal reported?

Reviews 2490 and 2491 supply the trap this review looks for: a budget that charges only one part
of what it holds.

## What was read

**Read here, at the lines each finding cites:**

- `cmap.rs`: the caps, `parse`, `absorb`, `override_with`, `take_ranges`, the inserts,
  `Mapping::get`, `each_addressable_code` and `stated_code_count`.
- `tounicode.rs`: the caps, `take_chars`, `take_ranges`, `take_sequence_range`, `insert_single`,
  `append` and `text_of`.
- `composite.rs`: `read_cmap` and the /CIDToGIDMap bound.
- `loading.rs`: `MAX_ADDRESSABLE_CODES`, `to_unicode`, `read_to_unicode`, `OutlineCache` and
  `Placed`.
- `loading/drawing.rs`: the cache, `upstream_defect` and `draw_bare_cff`.
- `loading/codes.rs`: `code_for` and `build_addressable_codes`.
- `upstream_defect/type1.rs`: `defect`, `run`, `call_other_subr` and `seac`.
- `type1.rs`: `parse`, `assigned_codes` and `upstream_defect`.
- `cff.rs`: `CodeToGlyph::read`, the INDEX readers, `draw_unless_defect`, `defect_in`,
  CHARSTRING_OPERATIONS, `Parts::read` and `FontDictParts::read`.
- `name_keyed.rs`: `new`.
- `cff_reals.rs`: `read_reals`.
- `provider.rs`: `OFFERS` and `offered`.
- `pdf-model` `content/font.rs`: `program_bytes`, `FontKey`, FONT_BUDGET, `keep` and the binding
  to the document. `type3.rs`: `Type3Font`.
- `read-fonts`' Type 1 parser: its collections.
- §9.10.3 in `doc/md/`.

**Four Sonnet passes.** Their full lists are this round's scratch:

- a census of prior findings over every review naming the crate (190 findings);
- the charstring walks, recursion and eexec;
- allocations, CMaps, caches and silent fallbacks;
- `skrifa` and `read-fonts`: their bounds and their `unsafe`.

A finding that rests on a census line and was not re-read says so in its `source`.

**Not read:**

- `truetype.rs`, `sfnt.rs` and `embed.rs`, past the census's lines;
- `pairs.rs`, past MAX_SUBTABLES;
- `substitute.rs`'s machine walk, past its two caps;
- `restate.rs`, `stretch.rs` and `metrics.rs`;
- `shaping/`;
- `variable_text.rs`'s use of `code_for`, past the call.

## What holds

- **The dependencies.** `skrifa` 0.47 and `read-fonts` 0.44 both `forbid(unsafe_code)`. The
  `unsafe` under them is `font-types`' bytemuck markers, which `doc/stack.md` accounts for and
  `unsafe_dependencies.rs` checks.
  - read-fonts bounds the charstring evaluator: a 513-operand stack, 10 levels of subroutine, 10^6
    operations per glyph, and one level of seac.
  - skrifa bounds `glyf`: 32 composite levels, 2 048 components and 65 535 points, all checked
    before it allocates. Its hinting VM stops at 10^6 instructions and 32 calls, and is used only
    for the tricky-font names (ADR 0727).
  - Every `maxp` field is a u16, so no declared size reaches a gigabyte.
  - The read-fonts Type 1 parser sizes nothing from a declared count, and decrypts eexec lazily.
- **This crate's own walks.** Subroutine depth is 10 everywhere, `callsubr` indices are
  range-checked, CHARSTRING_OPERATIONS is shared across a glyph's calls, and the CFF INDEX readers
  check every offset before use.
- **CMaps.** Ranges are stored as triples and never expanded. Singles, ranges, codespace and
  operands are capped before the push, and reaching a cap is reported by name.
  `each_addressable_code` asks its bound before it walks.
- **/UseCMap.** The chain is bounded at 4 on all three routes.
- **/CIDToGIDMap.** It is cut at 2^17 bytes, which loses nothing.
- **The keys.** FontCache's key is an `ObjectId` bound to the document's bytes, and the outline
  cache's key is (face, glyph). Neither can collide.
- **Laziness.** Fonts load at the `Tf` that names them.

**Not re-filed:**

- 2317-C09: the predefined-CMap memo, keyed by a document-supplied name. A hit also clones the
  whole map under the lock, which belongs to the same fix.
- 2321-W39: the outline cache bounded in entries. U05 is its byte half.
- 2331-N05 and the 2345 series: the interpreters' semantics.
- 2307-S03, 2391-Y11 and 2466-B01: the provider's requests.
- 2194-T03 and T04. U13 is T03's remainder.
- 2315-E04, 2307-S15 and 2366-Z01.

## The findings, by what a hostile font buys

**A crash (U01).** The Type 1 defect walk runs before every glyph of a document's own Type 1
program is drawn. It follows `seac` with no depth check. A glyph that accents itself recurses about
166 000 frames deep before the operation budget ends it, and the stack overflows first. read-fonts
refuses the same glyph, so only the walk in front of it crashes.

**Gigabytes from kilobytes:**

- **U02.** A /ToUnicode destination has no length bound, and a sequence range copies it 256
  times. §9.10.3 itself says "up to 512 bytes".
- **U03.** A bare CFF's glyph names are copied per glyph whatever their length, at load, on the
  page-one path.
- **U04.** The writers' CFF reader multiplies FDArray entries by Subrs items.

**Budgets that charge a part of what they hold (U05, U06):**

- **U05.** The outline cache is bounded in entries, and one outline can be hundreds of thousands
  of segments.
- **U06.** FontCache charges program bytes only. A Type 3 font costs nothing, so a document of
  Type 3 fonts is never evicted, and every table beside a program is free.

**Repeated work:**

- **U07.** CMap lookup is linear in ranges, per code shown. That costs even an ordinary CJK page
  thousands of comparisons per character.
- **U08.** `read_reals` is quadratic.
- **U09.** The worker's offer memo grows per character and is searched linearly.
- **U10.** The writers have no program-wide budget.
- **U11.** Overlapping `loca` ranges are copied once per glyph.
- **U15.** Two more products in the CFF writer.

**The rest:**

- **U12.** The operand stacks are uncapped.
- **U13.** An undecodable /ToUnicode is silently empty.
- **U14.** A /UseCMap cycle is caught only by depth.
- **U16.** No fuzz target draws a document's own program.

## Fix groups, in order

1. **G1-recursion** (U01, then U12). One check ends a crash class from a few bytes.
2. **G2-font-tables** (U02, U03, then U07). Cap the destination and the name length, both at
   values a format document states, before allocating. Then index the ranges.
3. **G4-font-memory** (U06 and U05 after A1719, then U09). Charge what a font keeps, not what its
   program weighs.
4. **G3-writers** (U04, U08, U10, U11, U15). Read each Private once, use one program budget, and
   cap the bytes written.
5. **G5-reports** (U13, U14).
6. **G6-instruments** (U16). It grows with each group: every group's first test goes into
   `crates/pdf-font/tests/hostile_programs.rs`.

## Questions

- **Q1719** asks what FONT_BUDGET charges (U05, U06).
- **Q1720** asks whether a /ToUnicode destination past §9.10.3's 512 bytes is refused or cut (U02).
