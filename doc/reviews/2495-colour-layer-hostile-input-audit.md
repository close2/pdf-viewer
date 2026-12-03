# Review 2495 — the colour layer, audited for what a hostile profile or function can make it do

2026-12-03. A read-only audit of `pdf-colour`: the ICC engine, ISO 32000-2 §7.10's four function
types, and §8.6's colour space parsing. It also covers the shading and mesh readers where they
evaluate functions or size an allocation, and the `pdf-model` sites that call them. It audits main
at `0c9cbbff5` and was worked in the worktree `pdf-viewer-audit`. Nothing was built or run. Each
finding is evidence from reading the code, and each names the failing test a fix round writes
first.

Findings:
[`2495-colour-layer-hostile-input-audit/findings.json`](2495-colour-layer-hostile-input-audit/findings.json),
`2495-L01` to `L09`: 5 high, 2 medium, 2 low.

## The question

CLAUDE.md principle 3 asks for explicit memory and time budgets against pathological content. This
review reads the colour layer the way a hostile ICC profile, function or colour-space chain would.
It asks:

- is every ICC tag offset, size and count checked before use, and is a lookup table's size bounded
  before allocation?
- is a Type 0 function's /Size product bounded?
- are Type 3 nesting and Type 4 programs bounded, and is a Type 4 program evaluated without
  recursion a program controls?
- are colour-space chains bounded in depth and breadth, with cycles stopped?
- is per-sample work priced or memoised?
- is every refusal reported with the fallback §8.6.5.5 names?

Reviews 2490 to 2493 supply the trap: a budget that charges only one part of what it holds. Here
it shows up four ways:

- a function budget priced in functions and spent in samples (L02);
- a sample bound that does not bound the corner walk (L01);
- a size bound applied after the decode it exists to prevent (L03, L05);
- a depth bound that leaves breadth free (L06).

## What was read

**Read here, at the lines each finding cites:**

- `icc.rs`: MAX_PROFILE, MAX_CLUT, MAX_TAGS, `Profile::parse` whole, `parse_curve`, `lut_of`,
  `parse_lut`, `parse_mft`, `parse_clut`, `parse_v4_table` and `curve_length`'s head.
  `Lut::apply` and `Lut::sample`.
- `function.rs`: MAX_VALUES, MAX_FUNCTIONS, MAX_STITCH_DEPTH and Budget. `parse_within`,
  `parse_group`, `parse_exponential`, `parse_stitching`, `parse_sampled`, `interpolation`,
  `parse_postscript`, `holds_the_sample_array` and `Sampled::eval_into`. `device_program`.
  `faults_excluded` and `promise_stack`. `compile_postscript`, `compile_block`, `set_jump` and
  `without_comments`. `evaluate_postscript`, and `copy`, `index` and `roll` in the evaluator.
  MAX_STACK.
- `colour/parsing.rs`: `parse_icc_based` and `parse_indexed`. `colour/separation.rs`:
  `parse_separation` and `nchannel_separations`. `colour/entries.rs`: `colourant_names`.
  `colour.rs`: MAX_DEPTH.
- `shading.rs`: MAX_FUNCTION_CELLS, MAX_PARSED_VALUES, `ramp`, `colour_into`, `FunctionColours`'
  `colours` and `row`, and `cells_within_budget`. `mesh.rs`: the /VerticesPerRow read and
  `lattice`'s head.
- `pdf-model`: `content/colour.rs`'s space selection and `separations`, `soft_mask.rs`'s /TR table,
  `content/marked.rs`'s transfer tables, and `tests/hostile_functions.rs`'s price test.
- `pdf-syntax`: `document/decoding.rs`'s entry points, the decoded-stream cache's `put` and
  DECODED_BUDGET, and `max_stream_len`.
- ISO 32000-2 §7.10.2 (Table 39's /Size; the sample-array sentence), §8.6.5.5, §8.6.6.3 to
  §8.6.6.5, and Annex C's Table C.1.

**Two Sonnet passes.** This round's scratch holds the full lists:

- a census of prior findings over every review's `findings.json`, keyed on the colour layer (73
  lines);
- a census of every allocation in `pdf-colour/src` sized by input, and of every recursion. The
  census found 16 allocation sites and 7 recursion cycles, and every cycle has a depth bound. Its
  calibration case (`icc.rs:2214`) came back named as planted. Its item 13 is L09, which was
  re-read here.

**Not read:**

- `colour/press.rs`, `ink_search.rs`, `inks_profile.rs`, `spots.rs`, `rgb_route.rs`,
  `extended_srgb.rs` and `print_conversion.rs`, past the census;
- `black_generation.rs` and `transfer.rs`'s application, past the tables `pdf-model` builds from
  them;
- `function/cubic_spline.rs` past its coefficient count, and `function/watch.rs`;
- `mesh.rs` past `lattice`'s head (2333-K02 and 2478-E02 audited the meshes);
- the ICC black-point procedure (2344 audited the engine's arithmetic);
- ICC.1's tag clauses, which were read only as the code's comments quote them.

## What holds

- **The ICC tag table.** The count is held to MAX_TAGS = 1024. Every offset and length goes
  through `checked_add` and `get`, so an entry that points past the profile is a `None`, not a
  read. Two signatures naming one offset are recognised and not parsed twice.
- **Each LUT's grid.** `points^inputs x outputs` is computed with checked arithmetic and held to
  MAX_CLUT = 2^22 before the samples are read, in both `mft` and `mAB`/`mBA`. `mft` inputs are at
  most 8, and the v4 inputs are capped as well. Interpolation walks at most 2^8 corners, and every
  index goes through `get`. Curves are capped at 2^17 points. A `para` of unknown type is the
  identity, not a read past the tag.
- **Type 0's /Size product.** It is checked (MAX_SAMPLES = 2^22, the spline's coefficients the
  same) and the stream is held to the array's length before any sample is read. The *product* is
  bounded. L01 is about the dimension count, which the product does not bound.
- **Type 3.** Nesting is held to MAX_STITCH_DEPTH = 8 on the way in and in `breakpoints`. A
  self-naming /Functions is refused (`tests/hostile_functions.rs`). A tree is held to 4096
  functions by one budget shared across `parse_group` too.
- **Type 4.** `{}` nesting is held to 32 in the compiler, which is the only recursion. The
  evaluator is a loop over forward jumps with a step ceiling of twice the program. The stack is
  held to MAX_STACK = 1000. `copy`, `index` and `roll` take their counts through saturating
  conversions and decline rather than grow. The device path refuses programs over 8192 steps.
- **Colour-space chains.** Every route through `parse_at` (Indexed's base, a Separation's or
  DeviceN's alternate, /Process, /Colorants, an ICCBased /Alternate, a named resource) adds one to
  a depth held to MAX_DEPTH = 8. A cycle is stopped by depth, not by a visited set, and for a
  chain that is enough. L06 is about breadth.
- **Memoisation where a page repeats a conversion.** Transfer functions (§10.5) and a soft mask's
  /TR are tabulated at 256 entries. Axial, radial and parametric mesh shadings sample a Ramp. An
  ICCBased space is remembered by object. Function-based shadings and images are the two
  unmemoised per-sample routes: L04 here, and 2493-Y02.

## The findings, by what a hostile file buys

**One integer stops the process** (L09). A Type 5 shading's /VerticesPerRow is reserved per row
with no upper bound. At 2^60 the reservation panics with 'capacity overflow'. At 2^40 the
allocation fails and the process aborts.

**One evaluation never returns** (L01). A Type 0 function whose /Size is forty 1s passes every
check and walks 2^40 corners per call. As a 40-colourant DeviceN's tint transform, it does so on
the first fill.

**One parse fills the machine** (L02, L03, L05).

- A Type 3 of 4095 references to one Type 0 builds 4095 copies of its samples, at up to 32 MiB
  each.
- With a stream that inflates to 1 GiB, the same tree inflates 4095 GiB, because the decode runs
  before any of the colour layer's own bounds and the 4 MiB cache keeps none of it.
- A Type 4 program is compiled whole before its bound is asked.

**One shading takes hours** (L04). A function-based shading evaluates its program per cell at up
to 2^22 cells, with no price and no deadline. The device path hands the processor exactly the
programs too long for the device.

**Breadth under simulation** (L06). A DeviceN space's colourants are unbounded in number. Under
§10.8.3's simulation the /Colorants fan out to about K^4 parses.

**Smaller** (L07, L08). The ICC parsers reserve what a header states before they check the tag.
Every refusal by a budget is silent, or is reported as an unsupported shading.

## Fix groups, in order

1. **G0-mesh-row** (L09). Bound /VerticesPerRow by what the stream can hold before reserving. It
   is one line, and it is the only panic.
2. **G1-evaluation-cost** (L01, then L04). Leave dimensions of /Size 1 out of the corner walk and
   bound the rest. Then price a function-based patch as cells x evaluation cost, coarsen or refuse
   past the price, and check a deadline per row. Share the pricing with 2493-Y02's G2.
3. **G2-function-budget** (L02, L03, L05). Charge the tree in held values. Memo members by
   reference. Decode each colour-layer stream under the length its reader can use, which shares
   2493-Y04's fix. Check the instruction bound per push.
4. **G3-colour-space-breadth** (L06). Bound the colourant count, parse each /Colorants entry once,
   and refuse special-family alternates first (2333-K04).
5. **G4-icc-and-reports** (L07, L08). Check tag length before reserving. Carry a typed reason from
   both parsers to the page's report, with §8.6.5.5's fallback named.

Every group's first test goes into `crates/pdf-model/tests/hostile_functions.rs`, or a
`crates/pdf-colour/tests/hostile_colour.rs` beside it, under a counting global allocator and a
processor-time bound. That way the file grows into the instrument 2490-N14 found missing.

## Not re-filed

These are adjacent and already filed:

- 2493-Y02 and Y04 (images' per-sample conversion and whole-chain decode);
- 2491-Q10 (Indexed lookup expansion);
- 2333-K03, K04 and K05 (Indexed tables, tint transform counts and special alternates, CIE
  entries);
- 2344-I01 to I11 (ICC engine arithmetic, shape checks, the uncharged memo);
- 2327-H02 and H03 (profiles and functions parsed per page and per use);
- 2315-E02 and E03 (pdf-colour outside the repair census, /Matrix);
- 2184-B02 (no /Alternate);
- 2308-T06 (Type 4's errors' expected values);
- 2038-B09, B10 and B25.

## Questions

None. Each fix is a bound whose value a measurement or the standard's own text supplies (Annex C's
32 is history and not a requirement, so a bound there is ours under principle 3). Each refusal has
a typed home to go to.
