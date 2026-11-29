# 2384 — Content stream operators and the graphics state audited against clause 8

A read-only audit of main at `795f3ddc6`. It built nothing and ran no gate. I worked in the
worktree `pdf-viewer-audit4`.

The question: does `pdf-model`'s content interpreter handle every operator of Table 50, in the
object states Figure 9 allows, with the operands its tables state? Does it hold §8.4's graphics
state the way §8.4.2, §8.4.5 and §8.7.3.1 say: across `q`/`Q`, into forms, and into a pattern's
cell? The evidence is the code, ISO 32000-2 in `doc/md/`, and the tests that exist. Each finding
names the failing test a fix round writes first. Findings already filed by reviews 2038, 2155,
2161 and 2194 and by this week's audits are not filed again; where one of them touches a line
below, the line says which.

The findings are in `doc/reviews/2384-content-operators-audit/findings.json`, ids `2384-C01` to
`2384-C07`: **7 findings, none high, 3 medium and 4 low.**

## The findings

| id | severity | one line |
|---|---|---|
| C01 | medium | A `q` past `MAX_STATE_DEPTH` is refused, but its `Q` still pops. Every later `Q` restores one level early. The one corpus witness at the bound nests 337 deep, so 81 of its levels are mis-held. |
| C02 | medium | A coloured tiling pattern painting a `d1` glyph runs its cell under the glyph's restriction. The cell's colours and transparency are dropped, and the cell paints with the pattern itself. |
| C03 | medium | A tiling cell's matrix comes from the stream of the `scn`, and its starting state from the stream where it is painted. A pattern selected on the page and painted in a form starts from the form's state. |
| C04 | low | A stream that ends with a `q` open is reported by neither the interpreter nor the grammar. |
| C05 | low | Figure 9's object states are read only for text operators outside `BT`/`ET`. Colour inside a path, a path inside `BT`, and `d0`/`d1` out of place all run with no report. |
| C06 | low | A `Q` inside a text object restores `Tm` and `Tlm` from an entry pushed outside any text object, or inside an earlier one. |
| C07 | low | A comment says rendering intent affects nothing. The line under it sets the intent every ICC conversion reads. |

**Wrong pixels in valid files.** C02 and C03. Both need the paint to happen in a different
stream from the `scn`: text in a Type 3 font, or a form that inherits its colour. Then the cell
starts from the wrong state. Where that state's fill is the pattern, a cell that paints before
it sets a colour draws the pattern inside itself until a depth bound stops it. The shading path
already captures its state at the `scn`, under §11.6.7's sentence; the tiling path does not.

**Wrong pixels in a real malformed file.** C01, on `0546285.pdf`. C06 needs a `q`/`Q` pair split
across a text object's boundary.

**Silence.** C04 and C05 change no pixel. They are repairs the page does not report.

## The brief's list, item by item

Held means the code does what the clause says, or states a deliberate choice beside it with an ADR.

- **Every operator of Table 50 is handled or refused by name.** Held. `Operator::of`
  (`content/reader.rs`) spells all 73. `run_operator` sends each to one family method. A keyword
  Table 50 does not list is reported outside `BX`/`EX` and ignored inside one (§7.8.2). `F` is
  read as `f`. `i` is read and unused, under §10.7.2's permission.
- **Operators outside their object state.** Text-showing and text-positioning operators outside
  `BT`/`ET` are a logged repair, drawn at the identity matrices (ADR 3353). A nested `BT` ends
  the open object and is reported, and so is a stray `ET`. Everything else is C05. Colour
  inside a path is applied to the paint that ends the path, the repair any reader makes, with no
  report. `d0`/`d1` outside a glyph description are dropped. `l`, `c`, `v`, `y` with no current
  point are refused and reported (2194 M028).
- **Operand count and type.** Held as far as 2194-B08, 2155-B04, 2161-B02 and 2161-B03 left it.
  An operator gets the last of the operands in front of it (§7.8.2's "immediately precede").
  One short of its count is dispatched and logged, and leftovers are logged.
  `grammar.rs` holds the same table for the validator, and a test holds the two together.
  This audit found nothing new here.
- **`q`/`Q`.** An unmatched `Q` is ignored and logged (ADR 3541). Nesting is bounded at 256
  (ADR 0271), and the matching `Q` past the bound is C01. A `q` left open at the end is C04.
  The page's `/Contents` array is read as one stream, so its state crosses from one member to
  the next as §7.8.2 and §8.4.2 require (2038-T63). Nothing crosses from the page into the
  annotations: each appearance starts from `GraphicsState::initial` (`annotations.rs:479`).
  A form's leftover state is discarded at its `Do`, as §8.10.1's step e) says.
- **`BX`/`EX`.** Held. Inside a section an unknown keyword and its operands are dropped with no
  report. An `EX` with nothing open, or a stream ending inside a section, is a logged repair.
  `q`/`Q` and the sections are independent (2038-T160).
- **Inheritance into forms.** Held. A form starts from the state at its `Do`, with `/Matrix`
  concatenated and the clip narrowed to `/BBox`. Its pattern base and §11.6.7's initial
  parameters are swapped for the form's own (`xobject.rs:277`, `run.rs:117`).
- **Inheritance into patterns.** For a shading pattern, held: the definition is built at the
  `scn` from the parent stream's initial parameters, plus the pattern's own `/ExtGState`, per
  §11.6.7 (`pattern/initial.rs`, ADR 2081). For a tiling pattern, C02 and C03. The parts that
  hold: the cell's alpha, blend mode and soft mask are reset per §11.6.7, the cell's `/BBox`
  clips inside the path's clip, and a pattern inside a cell is anchored to the cell (ADR 0430).

## Every key of Tables 57 and 58, as `apply_ext_gstate` reads it

| key | reading |
|---|---|
| `LW` `LC` `LJ` `ML` `D` | Applied, through the same range clipping as `w` `J` `j` `M` `d` (§8.4.1). `J`/`j` codes outside the range are 2155-D01; a `D` element that is not a number is 2155-B04, now reported. |
| `RI` | Applied, and skipped inside an uncoloured figure. §8.6.8 lists the `ri` operator but not the `/RI` entry, so the skip goes beyond the list. No mark in such a figure converts a colour under its own intent (the poured colour carries the caller's reading, `cell.rs`'s `TintBinding`), so no pixel follows. Noted, not filed. |
| `OP` `op` `OPM` | Applied, with `op` defaulting to `OP` as Table 57 says. An `OPM` other than 0 or 1 reads as 0 without a report (2194-T05's class). |
| `Font` | Applied (2038-T115). |
| `BG` `BG2` `UCR` `UCR2` | Applied as §10.4.2.4's pair, read at the paint, and skipped inside an uncoloured figure per §8.6.8. |
| `TR` `TR2` | Applied: `TR2` first, `/Identity` and `/Default` end the transfer, and they are skipped inside an uncoloured figure. |
| `HT` | Only its `TransferFunction` entries are read, because §10.5's transfer applies to a screen. The screen itself is inapplicable under §10.6's own condition (CLAUDE.md, clause 10). |
| `HTO` | Not read: it positions a halftone, which is inapplicable for the same reason. |
| `FL` | Read and unused, under §10.7.2's permission. |
| `SM` | Applied. It is the tolerance for sampling a shading (§10.7.3). |
| `SA` | Applied in part: a sub-pixel line is drawn one pixel wide. Grid-fitting is declined by ADRs 0028 and 0848. |
| `BM` | Applied; an array takes its first recognised name. An unknown name is a logged repair. |
| `SMask` | Applied, built under the state in force at the `gs` (§11.6.5.2). |
| `CA` `ca` | Applied, clamped, and skipped in a `d1` glyph (Table 111). |
| `AIS` | Applied, and the change is noted where it moves (§11.6.4.3). A non-boolean is silent (2194-T05). |
| `TK` | Applied outside a text object. A `gs` inside one sets every other key and not this one, as §9.3.8 requires. |
| `UseBlackPtComp` | Applied, and skipped inside an uncoloured figure per §8.6.8. |

## Fix groups, in order

1. **G1, a pattern cell's starting state (C02, C03).** Capture the parent stream's initial state
   in `Tiling` at the `scn`, beside `to_page`. Run a coloured cell with `uncoloured`,
   `shape_only_glyph` and `glyph_depth` cleared, as `soft_mask.rs:373` does for a group. The
   §8.6.8 reading is a choice and wants an ADR. `pdf-model` only.
2. **G2, the graphics state stack (C01, C04, C06).** Count refused saves so their `Q`s pop
   nothing, or charge a saved state to `MAX_LIST_BYTES` in place of the depth count. Log a save
   left open, in the interpreter and in `Grammar::end` together. Mark each entry with the text
   object its `q` ran in.
3. **G3, Figure 9's object states (C05).** Add one object-state field to the machine and to the
   grammar, and one repair class per context. Drawing stays as it is.
4. **G4, documentation (C07).** One sentence.

## What was read and what was not

Read: `content/run.rs`, `run/machine.rs`, `run/graphics.rs`, `run/text_ops.rs`,
`run/compat_type3_ops.rs`, the operator table in `content/reader.rs`, `content/grammar.rs`'s
table, roles and end, `content/ext_gstate.rs`'s `apply_ext_gstate`, `pdf-colour`'s
`Transfer::read`, `pattern.rs`, `pattern/initial.rs`, `pattern/cell.rs`, `pattern/tiling.rs`,
the form setup in `xobject.rs`, `text/type3.rs`'s glyph run, and the annotation pass's initial
state. ISO 32000-2 §7.8.2, §8.2 (with Figure 9's prose), §8.4.1, §8.4.2, §8.6.8, §8.7.3, §9.4.1,
§9.4.2 and Tables 110 and 111. Review 2194's inventory rows M010–M029, and the summaries of
every earlier review's findings on clauses 7.8, 8.2, 8.4 and 8.10.

Not read: the divided reading (`divide.rs`, `divide/pipeline.rs`), which carries state across
pieces of one stream (ADR 1880). `text/show.rs`'s glyph placement, which is review 2331's.
`apply_ext_gstate_font`, `BlackGeneration::read` and `soft_mask::entry_with_output_intent` past
their call sites. Figure 9 itself is an image in `doc/md/`; its prose and Table 50's categories
stood in for it.
