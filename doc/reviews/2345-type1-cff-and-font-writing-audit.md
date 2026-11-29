# 2345 — The Type 1 and CFF interpreters and font writing audited

Round 2345, read-only, on main at `1acbe1ef0`. Worked in the worktree `pdf-viewer-audit5`. No build
and no `cargo` command of any kind. The findings are in
`doc/reviews/2345-type1-cff-and-font-writing-audit/findings.json`, in review 2038's schema.

## What was audited

This audit covers what review 2331 left unread. It reads the code against three Adobe documents:
the Type 1 Font Format, Technical Note #5176 (CFF) and Technical Note #5177 (Type 2 charstrings).
It also reads the code against ISO 32000-2 §9.6.2, §9.9 and §9.9.2. None of the three Adobe
documents is held under `doc/` (T11). They were read from copies that earlier rounds had
downloaded.

**The charstring interpreters are not in this tree.** `pdf-font` hands every Type 1 and Type 2
charstring to `read-fonts` 0.44.0 (`src/ps/cs.rs`, `type1.rs`, `cff/`). It does so on ADR 0006's
argument, which the comment at the head of `type1.rs` repeats. So most of section 3's checklist is a
reading of that dependency:

- eexec and charstring decryption;
- every operator, including flex, hint replacement, seac and OtherSubrs;
- INDEX and DICT parsing, FDSelect, charsets and encodings.

Two Sonnet subagents read it against the documents: one read the Type 1 side, the other CFF and
Type 2. Every finding filed here was re-read at its cited lines.

Read in the tree:

- **Interpreter wrappers and matrix:** `cff.rs`'s `units_per_em`, `draw`, `evaluated_widths`,
  `horizontal_metric` and `nominal_width`, and the composition of the FDArray `FontMatrix` (ADR
  2180) against `read-fonts`' `transform`.
- **Type 1:** `type1.rs`'s matrix, width and budget paths.
- **Subsetting:** `embed.rs`'s TrueType subset (composite closure, `hmtx`, table directory, tag),
  `embed/reach.rs`, `embed/accented.rs`, `embed/type1c.rs`, and `embed/cff.rs`'s closure, Top
  DICT and Font DICTs.
- **Writing and naming:** the head of `type1_to_cff.rs`, `subset_tag.rs`, and `variable_text.rs`'s
  subset, `/CIDToGIDMap` and `ToUnicode` writers.
- **Archive:** `pdf-transform`'s `archive/fonts/pack.rs` `written_program`.

## What holds

- **Decryption is the format's.**
  - eexec uses key 55665, with c1 = 52845 and c2 = 22719, and discards four bytes. Hex is detected
    from the first four ciphertext bytes.
  - Charstrings use key 4330 and `lenIV`, which defaults to 4 (−1 means unencrypted). It applies to
    `Subrs` and `CharStrings` both.
- **The number encodings are right in both formats**, and so are most operators:
  - Type 1: `hsbw`/`sbw`, `closepath` keeping the current point, `div`, flex's seven points, and
    nesting at 10.
  - Type 2: width detection, every curve operator including `flex1`'s larger-delta rule,
    `hintmask` byte counts with implied `vstem`s, and subroutine bias.
- **CFF structure is read as the note gives it**: INDEX bounds; DICT operand forms; FDSelect
  formats 0 and 3; charset formats 0 to 2 with the three predefined charsets; encoding formats 0
  and 1 with supplements.
- **ADR 2180's composition is consistent.** `read-fonts` concatenates the Top DICT and FDArray
  matrices and rescales the outline to the Top DICT's units per em. `cff::units_per_em` reads the
  same Top DICT scale, unrounded. So a CID-keyed font's outline and its normalisation agree whether
  the scale is stated in the Top DICT, in the FD, or in both.
- **Subsets keep every glyph a page uses.**
  - **TrueType:** `Face::closure` follows composite components to a fixed point and renumbers them
    in `glyf`.
  - **CFF:** the closure walks each kept charstring with a shared stack and hint count. It notes
    every subroutine entered and stubs the rest, which keeps the count and so the bias. Arithmetic
    and reserved operators answer `Unfollowable`, and the writer then keeps everything.
  - **seac:** `endchar` in its seac form is composed into one outline (ADR 1486). Composition is
    refused when a path came before it, or when a component is itself accented.
  - `.notdef` is always kept.
- **§9.9.2's names are kept.** Six letters come from a digest of the program and of the kept
  glyphs. `SubsetNames` keeps two subsets in one file apart, and keeps them apart from the tags
  the document already states. `/CIDToGIDMap` is written wherever the subset renumbered. The
  `ToUnicode` entries are keyed by the CIDs the stream shows.
- **The operation budget holds (ADR 2572).** One million operations are shared across a glyph's
  calls, in the dependency and in each of the tree's walks. The program-wide seac walk is capped at
  32 million.

## Findings

| id | severity | one line |
|---|---|---|
| T01 | medium | A flex inside a seac accent ends in `setcurrentpoint` without the accent's offset, so every later segment of the accent is displaced; Type 1 programs written as CFF carry it |
| T02 | medium | Type 2's arithmetic, storage and conditional operators (TN 5177 §§4.4–4.6) are not implemented; the stack is cleared and the path drawn wrong, silently |
| T03 | medium | A Type 1 `/FontMatrix` with a zero fourth element (a quarter turn) makes the whole program unreadable, and a substitute is drawn |
| T04 | low | `endchar` inside a subroutine does not end the glyph; the tree's walks stop there, so walk and renderer disagree |
| T05 | low | The seac placement (`adx − asb + sbx`) and the always-curved flex are inherited readings that no ADR records |
| T06 | low | A Type 1 program's units per em is still a rounded integer: ADR 2180's "found, not fixed" |
| T07 | low | Fractional `defaultWidthX`/`nominalWidthX` are floored by the reader and by `with_advances`, so restated widths are half a unit off for a reader that keeps the number |
| T08 | low | The OtherSubrs `pop` protocol is not modelled; hint replacement finds `subr#` only through a stale stack slot |
| T09 | low | Missing operands read stale stack slots, odd curve counts skip operands, and the stack holds 513 entries; nothing reports any of it |
| T10 | low | `CharstringType` is never read; a value of 1 is drawn as Type 2 |
| T11 | low | The three Adobe font documents are not under `doc/`, so no quotation of them can be checked |

T01 to T03 change the pixels of a well-formed page. T04 and T08 to T10 are reached only by unusual or
malformed programs. T06 and T07 move a width by less than ISO 19005-2's tolerance, except where a
width already sits near it.

**One finding reaches a written font.** T01's displaced path is written into every Type 1 program
that `type1_to_cff.rs` writes as CFF. That writer's proof reads the result back through the same
interpreter, so it cannot see the displacement.

The audit found no subset that drops a glyph a page uses, and no written font another reader would
reject on structure.

## Not filed

The subagents reported these. Each was read here and not filed:

- **An empty Global Subr INDEX at the end of a CFF is refused.** A valid CFF always has data after
  that INDEX, because the CharStrings follow it.
- **`seac_components` reads Top DICT 0's charset.** §9.9 gives a PDF's CFF one font.
- **An implicit seac places its base at the current point.** That differs only after a path the
  tree's composition already refuses.
- **FDSelect format 4 is accepted in CFF1, and the arrays are not bounded by `nGlyphs`.** The
  charstring lookup bounds them afterwards.

## Fix groups, in order

1. **G1-type1-interpreter (T01, T04, T08)**: three upstream reproducers. Carrying the patches meanwhile
   is Q1264.
2. **G2-type1-matrix (T03, T06)**: one matrix reading in the tree, which also fixes the rounding.
3. **G3-type2-operators (T02, T09, T10)**: refuse by name in the tree first, then implement upstream.
4. **G4-cff-widths (T07)**: real-valued widths in `nominal_width` and `with_advances`.
5. **G5-readings (T05)**: one ADR, then tests at the adopted reading.
6. **G6-evidence (T11)**: three documents into `doc/` and `doc/md/`.

## Not read

- `restate.rs` beyond its module comment, and `type1_to_cff.rs` beyond its head.
- The `/W` and `ToUnicode` writers of `pdf-transform`'s `archive/fonts/`, except `pack.rs`.
- `shaping/` and `pairs.rs`, beyond the head of `pairs.rs`.
- The hinting in `read-fonts`' `hinting.rs` and in skrifa.
- The multiple master blend operators (OtherSubrs 14 to 18).
- No corpus census was taken, so none of the findings is sized.
