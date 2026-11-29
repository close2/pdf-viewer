# 2386 — Type 3 fonts audited

A read-only audit of main at `795f3ddc6`. I worked in the worktree `pdf-viewer-audit6`. It built
nothing and ran no gate.

The question is whether a Type 3 glyph lands where the file puts it, in the colour the file gives
it. The code read is `pdf-model`'s `type3.rs`, `content/text/type3.rs`, `content/run/compat_type3_ops.rs`,
the Type 3 branches of `content/text/show.rs` and `content/font.rs`, and the §8.6.8 machinery the
description reaches (`run.rs`'s colour intercept, `ext_gstate.rs`, `image.rs`, `pattern/cell.rs`,
`transparency/soft_mask.rs`). It was read against ISO 32000-2 §9.6.4 with Tables 110 and 111,
§9.3.6, §9.4.4, §8.6.8, §9.10.2 and Errata Collection 3's Issues #111 and #128. Each finding names
the failing test a fix round writes first.

The findings are in `doc/reviews/2386-type3-fonts-audit/findings.json`, ids `2386-J01` to
`2386-J05`: **5 findings: 2 medium and 3 low.**

## The findings

| id | severity | one line |
|---|---|---|
| J01 | medium | A `d1` glyph painted with an inherited coloured tiling pattern runs the pattern's cell with its colour operators ignored, so the glyph fills black instead of the pattern. |
| J02 | medium | A Type 3 font refused for `NoCharProcs` or `NoEncoding` does not advance the text matrix, so later text in the same text object is drawn at the refused string's start. |
| J03 | low | Codes shown inside a glyph description still push text-layer entries (empty spans), which selection highlights and hit-tests. |
| J04 | low | `/FontMatrix` takes the first six numbers left after dropping non-numbers, and records no repair. |
| J05 | low | A wrong-typed `/Resources` or `/CharProcs` value is read as absent, and nothing says so. |

**Wrong pixels today.** J01. Table 111 says a `d1` glyph's "colour shall be determined by the
graphics state in effect each time this glyph is painted". When that colour is a coloured tiling
pattern, it is the cell's own colours. §8.6.8 restricts figures "whose colours shall be specified
separately each time they are used". The pattern was specified by the page, outside the
description, so its cell is not a figure the glyph defines. The tree reached the same conclusion
for a soft mask (`soft_mask.rs`, ADR 0173) and clears both flags there. The tiling cell is the
one place left where the flag leaks in.

**Wrong placement today.** J02. It affects malformed files only. The font dictionary still states
everything §9.4.4 needs, and an outline font refused the same way already advances.

## The brief's list, item by item

- **FontMatrix composition.** Held. The glyph's CTM is `FontMatrix × Trm`, with `Trm` including
  `Tfs`, `Th`, `Ts`, `Tm` and the CTM (`content/text/type3.rs:96`), so non-uniform, rotated and negative
  matrices compose as §9.6.4 states. The advance is `a × w`, the horizontal component of the
  transformed width, as Table 110 says. A matrix with no inverse refuses the font by name (ADR
  0914). Array shape is J04.
- **Advance: `d0`/`d1` against `/Widths`.** `/Widths` wins, and the description's `wx` is never
  read. ADR 2847 places this on §9.2.4. A disagreement is a file defect that the archive validator
  reports and the viewer does not. Not filed: the reading is decided and the viewer draws per the
  spec.
- **`d1` ignores colour, `d0` honours it.** Held for Table 73's twelve operators, `ri` and `sh`
  (`run.rs:281`), for the `gs` entries (`ext_gstate.rs`), and for images other than masks, inline
  or not (`image.rs:353`, with `IM` expanded in `inline_image.rs:433`). Table 111's "including
  transparency" is held by `shape_only_glyph`. Both flags are restored at the glyph's end, so a
  nested `d0` inside a `d1` stays restricted, as "invoked from within" says. The one leak is J01.
- **`/Resources` fallback.** Held under Errata Collection 3's Issue #128: the glyph stream's own
  dictionary, then the font's, then the page's, never the invoking form's (ADR 1059). An imported
  page swaps `page_resources` (`xobject.rs` `enter_imported`). A wrong-typed entry is J05.
- **Glyph caching.** There is no Type 3 glyph cache. Each code shown runs its description again,
  so there is no key to get wrong. The font is cached by `FontKey` per page and across pages, and
  the across-page hit repeats the damaged-`/CharProcs` report (`font.rs:869`). Whether
  re-interpretation costs a TeX bitmap-font page enough to be worth a cache keyed by
  (description, FontMatrix × CTM, inherited colour for `d1`) is a measurement nobody has taken.
  Not filed without one (principle 2: measured, never assumed).
- **Recursion.** Held. Re-entering a running description is refused at the re-entry by stream
  identity and reported as `NestingCycle` naming the glyph (ADR 1792, Issue #111). Other nesting
  is bounded by `MAX_FORM_DEPTH`. Fan-out is 2331's and 2307's and is not re-filed.
- **Text rendering modes.** Held to §9.3.6's Type 3 list: modes 3 and 7 run nothing, the rest run
  the description, and 4 to 7 add nothing to the clip (`show.rs` `draw_code`). The empty
  accumulator at `ET` is 2373's.
- **Stroke adjustment.** Nothing is Type 3 specific. The description inherits `SA` with the rest
  of the state and strokes in the glyph's CTM, as §9.6.4 says. No finding.
- **Extraction and selection boxes.** Extraction follows §9.10.2's order: `/ToUnicode`, then the
  AGL name, then the printable-ASCII code as a documented choice. The quad ignores `/FontBBox`,
  which is 2331-N04 and covers flipped and rotated matrices too. Not re-filed. The inner-text
  entries are J03.
- **An unknown code.** Held. No name or no `/CharProcs` key paints nothing and advances by
  `/Widths` (§9.6.4 b), §9.6.5.3's NOTE). A code beyond one byte names nothing.
- **Inline images and shadings in a description.** Held. An inline image is an ordinary image to
  §8.6.8, and `sh` is ignored under `d1` and painted under `d0` in glyph space. A pattern selected
  inside the description is anchored to glyph space (ADR 3653).

## Not re-filed

2331-N04 (the Type 3 quad), 2331 and 2307's Type 3 fan-out, 2368's Type 3 cursor (2161-B05, fixed),
and 2373's empty clip accumulator.

## Fix groups, in order

1. **G1-type3-pattern-cell (J01)**: clear both flags for a `/PaintType 1` cell, with an ADR beside 0173.
2. **G2-refused-type3-advance (J02)**: a metrics-only Type 3 font where `/FontMatrix` reads.
3. **G3-type3-text-layer (J03)**: one `glyph_depth` gate.
4. **G4-type3-silent-reads (J04, J05)**: repair classes for the three wrong-shaped entries.
