# 6279 — The CMYK corners are a choice, and say where they came from

Session 2759. Status: **accepted**; the re-derivation is **asked** (`doc/questions/Q2260`).
Context: CLAUDE.md principle 5; ISO 32000-2 §10.3.2, §10.4.2.1, §10.4.2.5; ADRs 0009, 0042, 0484;
review 2308 finding D01. Code: `crates/pdf-colour/src/colour/device_cmyk.rs` (`CMYK_CORNERS`'s
comment, `cmyk`'s). Test: `pdf-colour` `colour::tests::the_assumed_press_is_these_sixteen_corners`
(renamed from `the_process_inks_are_the_published_ink_appearances`).

## Context

`CMYK_CORNERS` said its four single inks were process inks' published appearances "with the
overprints that follow from them". Recomputed (review 2308's `cmyk.py`), no model makes the eleven
multi-ink corners follow: a multiplicative overprint gives red (236, 0, 0) against (237, 28, 36). The
commit that wrote the table says what they are: values read off a swatch drawn by poppler, mupdf
and Ghostscript. The cyan is (0, 173, 239), one level from `#00AEEF`, so the single inks are not
the published list either. The interpolation's own tests (0.5 C, 0.25 K, 0.25 CMY) do recompute
exactly from the table, and they stay.

## Decision

1. **The comment says it plainly.** The sixteen numbers are a choice under §10.3.2's NOTE, and
   their source is other renderers' output, which principle 5 does not accept as a derivation. Only
   paper's white follows from the clause. The sentences that drew evidence from other readers'
   agreement with the table are removed: agreeing with the source of the numbers proves nothing
   about them.
2. **The test pins the choice under that name.** Its values are unchanged, and nothing is drawn
   differently.
3. **The derivation is put to the owner.** Evaluating a named press characterisation at the
   corners through `crate::icc` would give numbers anyone can recompute. But it moves every
   `DeviceCMYK` page, and the standard names no press, so the choice of press is the owner's (Q2260,
   which suggests the CMYK profile the tree already ships).
