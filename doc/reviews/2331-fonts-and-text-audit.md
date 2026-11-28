# 2331 — Fonts and text audited against clause 9

Round 2331, read-only, on main at `780363e65`, worked in the worktree `pdf-viewer-audit3`. No
`cargo` command ran (brief section 1). The findings are in
[`2331-fonts-and-text-audit/findings.json`](2331-fonts-and-text-audit/findings.json), in 2307's
schema: 2038's, plus a severity, a failing test and a fix group. Each finding gives its file and
line, the clause or principle, the evidence, the failing test a fix round writes first, and the fix
group.

## What was audited

Clause 9 was read in `doc/md/` at §9.3.3, §9.3.6, §9.4.3, §9.4.4, §9.6.4, §9.6.5 (all four
subclauses), §9.7.4.2, §9.7.4.3, §9.7.5.2, §9.7.6.2, §9.7.6.3, §9.10.2 and §9.10.3. The code was
read against them at these sites:

- `pdf-font`: the TrueType route (`truetype.rs`), glyph names and base encodings
  (`glyph_names.rs`, `encoding.rs`), the CMap reader (`cmap.rs`), composite selection
  (`loading/glyphs.rs`), widths (`metrics.rs`), the CFF scale, ToUnicode (`tounicode.rs`), the
  predefined CMaps and §9.10.2's third method (`predefined.rs`), substitution's family choice
  (`substitute.rs`), and the hinting instance (`loading/drawing.rs`).
- `pdf-model`: the text operators (`content/run/text_ops.rs`), the show loop
  (`content/text/show.rs`), §9.4.4's arithmetic (`placement.rs`), the clip at `ET`
  (`end_object.rs`), glyph stroking in user space (`paint.rs`), and Type 3 (`type3.rs`,
  `content/text/type3.rs`).

Two censuses went to Sonnet subagents. One looked at where font and text tests take their expected
values. The other looked at the bound on each place untrusted font data is interpreted. Every site
filed here was re-read at its cited lines. The clause 9 ledger rows all read `implemented`.

## What holds

- **§9.6.5.4 is followed step by step, and the reader's own tiers are separate and recorded.**
  - The symbolic route tries (3, 0) in its four ranges, and (1, 0) only when there is no (3, 0).
  - The name route goes through (3, 1) by AGL, then through (1, 0) by Mac OS Roman, with
    Table 113's sixteen entries and the currency/Euro replacement, then through `post`.
  - Undefined dictionary entries are filled from StandardEncoding.
  - The tiers the clause leaves to the processor come after all of that, and the codes they
    answered are kept for the PDF/A check.
- **§9.7.6.2 and §9.7.6.3 are exact.**
  - Codespace matching is per byte.
  - Invalid-code recovery follows rules a) and b), with ties going to the shortest codes.
  - Character mappings are asked before notdef mappings, and CID 0 is last.
  - A cidrange is consecutive and a notdefrange is constant.
  - `/UseCMap` overriding is settled pair by pair.
- **§9.4.4's arithmetic is right in both writing modes.**
  - `Th` scales `tx` only. `TJ` adjustments are scaled by `Th` only horizontally.
  - The position vector `v` is subtracted in glyph space.
  - A Type 3 advance takes the horizontal component of the transformed width, as Table 110 says.
- **§9.3.6 is right.**
  - An empty accumulated path sets no clip.
  - Type 3 glyphs add nothing to the clip.
  - Modes 3 and 7 still advance the pen and still feed the text layer.
  - Strokes are made in user space.
- **Every bound the census looked for exists**, except the one in N05:
  - CMap and ToUnicode entry caps, and `/UseCMap` depth 4;
  - CFF nesting of 10 and 1,000,000 operations per glyph;
  - the bfrange expansion cap of 256;
  - the `/CIDToGIDMap` cap;
  - `/W` ranges stored as runs.
- **The tests derive their values from the clause.** The census found no font or text assertion
  whose expected value is another implementation's output. Where poppler, mupdf or fontTools are
  named, they corroborate a value derived from the clause or from the font file's own bytes.
  `text_extraction.rs`'s pdftotext comparison is the robustness instrument `CLAUDE.md` describes,
  and its disagreements are read against the clause.

## Findings

| id | severity | one line |
|---|---|---|
| N01 | low | A TrueType glyph name meets the AGL Specification's `uniXXXX`/`uXXXX` algorithm before `post`, against the reading the same function argues for names with a period |
| N02 | low | `Tw` applies to a recovered, out-of-codespace one-byte code 32 |
| N03 | low | A ToUnicode bfrange with a scalar destination carries past the last byte, and a sequence destination stops at 255: one undefined region handled two ways, one of them unstated |
| N04 | low | A Type 3 glyph's text-layer quad ignores the required `/FontBBox`, so descenders fall outside their selection |
| N05 | low | The TrueType hinting interpreter's budget is skrifa's, and is stated and tested nowhere in the tree |
| N06 | low | Eleven font and text comments narrate what the code used to do |

None of these changes the pixels of a well-formed page. N01 and N02 change pixels or positions only
for files built to reach them. N03 and N04 change the extracted text and the selection.

## Not re-filed

- **Type 3 fan-out.** A Type 3 glyph graph with no re-entry, where 64 distinct descriptions each
  show the next one twice, is bounded only by `MAX_FORM_DEPTH`. It is the same class as
  **2307-S04** (form fan-out bounded only by depth), and ADR 1809 is the argument both have to
  answer. It belongs in that finding's fix, not in a new one.
- **Already filed.**
  - Standard-14 widths and their sources: 2308-T02 and 2308-D03.
  - `encoding::text_for`: 2038-B15 and 2038-B16.
  - The teaching documents: 2321-W*.

## Fix groups, in order

1. **G2-composite-codes (N02)**: one condition and two tests.
2. **G1-glyph-selection (N01)**: a reading to choose, then one test.
3. **G3-tounicode-ranges (N03)**: one rule for both destination kinds.
4. **G4-text-layer (N04)**: `/FontBBox` through `/FontMatrix`.
5. **G5-dependency-bounds (N05)**: one test and one sentence.
6. **G6-comment-history (N06)**: eleven restatements, then a gate.

## Not read

- §9.2, §9.5, §9.8 (except the flags the code cites) and §9.9 were not read in `doc/md/` here.
- `cff.rs` beyond its scale function: in particular, how a CID-keyed font's FDArray `/FontMatrix`
  combines with the Top DICT scale (ADR 2180) was not checked against skrifa's normalisation.
- `type1.rs`'s eexec and charstring paths, `restate.rs`, `embed/`, `shaping/` and `pairs.rs`.
- The renderers' glyph atlas and rasterisation.
- The hinting interpreter's behaviour, beyond its bounds.
