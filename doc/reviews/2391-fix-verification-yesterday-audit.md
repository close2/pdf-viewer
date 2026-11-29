# 2391 — The rounds of 2026-11-27/28 verified

Round 2391 is read-only and ran on main at `7c762306c`. It reread nineteen rounds against what each
one claims to build or fix: 2289 to 2306 and 2310. Most of these rounds built an owner answer, a
`doc/todo` row or a ledger row rather than a review finding; 2310 fixed review 2307's groups G1 and
G2. For each round it asked four questions:

- Does the change do what it claims, in every case the answer, finding, row or clause covers?
- Did it introduce a new defect (a silent path, a changed default, a missed caller, a launch cost)?
- Does its ADR hold against the clause it cites?
- Would its new tests fail without it?

The findings are in [`2391-fix-verification-yesterday-audit/findings.json`](2391-fix-verification-yesterday-audit/findings.json),
in 2038's schema with a `fix_round` and a fix group. There are 20 findings: 0 high, 9 medium and 11
low. Nothing was fixed, and no `cargo` command ran.

## Method

Six fresh subagents each read one thread of rounds: the diff, the record, the ADRs and the answer or
finding built, against the code at HEAD. Each searched the findings of review 2038 and of reviews
2307 to 2390 so that nothing was filed twice. Four medium findings were reread here against the code:

- Y01: `MAX_BARREN_OPERATIONS` is charged at `run.rs`'s operator branch only (`barren.rs:52`, `:75`).
- Y04: the `continue` on `subject.mirror(..)` returning `None` comes before `want_ancestors`
  (`redact/traces.rs`, the split loop).
- Y06: the 13.7.2.3.2 ledger note still says "never handed to a player" (`doc/conformance/ledger.toml:5376`).
- Y07: §13.7.2.2.5's sentence "it will only take effect if the RichMediaConfiguration subtype is 3D"
  (`doc/md/ISO_32000-2_sponsored_EC3.md:16029`) against `rich_media.rs:271-273`.

No finding was confirmed by a run.

## Verdicts, round by round

| round | claims | verdict |
|---|---|---|
| 2289 | a one- or three-component group meets the press through its colourants | Holds. Every route applies or refuses by name; the new expected values are derived. |
| 2290 | a copy nothing else draws takes the original's place (Q1111) | Holds, except the page-content decode report is dropped by the undrawn search (Y13) and an adopted form's marks are referenced twice (Y14). |
| 2291 | rich media presented embedded or windowed; instance matched to asset | The window geometry holds against Tables 339 and 340. /Toolbar is read for video against §13.7.2.2.5 (Y07); a refused PO/PV activation says nothing (Y08); Table 342's default reads the instance's subtype, not its asset's type (Y16). |
| 2292 | a direct entry restated where held; five projection methods | Holds, both halves. |
| 2293 | a shared holder restated; seven projection methods | The projections hold. The page's own resources now take a form's shading replacement outside the region (Y05). |
| 2294 | eleven projection methods | Holds. |
| 2295 | rich media view and animation read; rows take their states | Two ledger notes contradict the code their rows claim (Y06). Moving 13.7.2.2.4 and 13.7.2.3.6 out of scope agrees with A1116. |
| 2296 | nine projection methods | Holds. |
| 2297 | a snapshot stands while a player holds the clip | Does not close 13.7.2.3.5 for the default, opaque embedded video (Y03). |
| 2298 | a form starts from the leading its `Do` left in force | Holds against §8.10.1 and Table 103, except a form nested in a re-invoked form keeps the first walk's leading (Y19). |
| 2299 | Krovak Modified's polynomial carried | Holds against GN 7-2 §3.4.2.3. The awkward-classes walk was not read. |
| 2300 | Table 291's scroll is the wheel; a stream's wall clock is the worker's | Holds. |
| 2301 | a root's /Parent and a kid naming no object restated | Holds; the refusal walk and the restatement share `child` and `restatable`. |
| 2302 | a print spooled in CMYK through the intent's BToA | Holds, except a printer that takes no PDF is still sent `application/pdf` (Y17, latent: no window calls it). |
| 2303 | stray XMP character data cut; an iccMAX profile written as its alternate | Holds, except one merged result answers both ICC requirements, so one refusal refuses the other with the wrong sentence (Y18). |
| 2304 | XFA's merge built first; page one affords it | Nothing reaches the launch path today. "Affords it" weighs warm time only and no memory (Y09), and its timing argument cites an allowance CLAUDE.md does not state (Y20). |
| 2305 | the last three methods; §12.10.4 closes | The three methods hold. The row is closed while six methods GN 7-2 v74 documents are refused (Y02), and the southern Oblique Stereographic refusal goes unnamed in the note (Y15). |
| 2306 | an element a redacted copy partly lost is split (A1111) | The split holds. The nothing-to-split case no longer clears the ancestors' descriptions, a regression from the restate-whole path (Y04). |
| 2310 | 2307-S02, S03, S04, S16 | S02 closed. S04 is closed for its fixture only: a whitespace-heavy form reads ~2^19 times before the bound (Y01). S16 is closed for forward runs only (Y10). S03's count resets each wait (Y11). The amended A1135 is unbuilt (Y12). |

## The most serious findings

- **Y01.** 2307-S04's fix charges a barren reading by the operators it dispatches. A form whose stream
  is mostly whitespace or comments dispatches almost none, so a fan-out reaches it about 2^19 times
  before the bound, each a full lex of up to `max_stream_len`. The finding's cost class stays open.
- **Y02.** §12.10.4's row says `implemented` while Orthographic (9840), Equidistant Conic (1119),
  Mercator variant C (1108), Pseudo Plate Carrée (9825) and Vertical Perspective (9838, 9839) — all
  in the Guidance Note the tree holds, Orthographic with a worked example — are refused when a /WKT
  names them, and a test pins one refusal as expected.
- **Y03.** The default rich-media case never shows the snapshot 2297 built: the clip's own sound
  sends `PlayingIn`, and the opaque background is painted over it. The test sends no `PlayingIn`.
- **Y04.** Round 2306 turned a case that cleared the ancestors' `/ActualText` into one that keeps it
  while a page copy still reaches the ancestor.

## Fix groups, in order

1. **G1-budgets-and-confinement**: Y01, Y12, Y10, Y11 (building the amended A1135 closes Y01 too).
2. **G2-redaction-structure**: Y04, Y05, Y13, Y14.
3. **G3-rich-media**: Y03, Y06, Y08, Y07, Y16 (Y07 waits on Q1388 for its choice).
4. **G4-geospatial-row**: Y02, Y15.
5. **G5-xfa-launch-and-forms**: Y09, Y20.
6. **G6-print-and-archive-colour**: Y18, Y17, Y19.

## Not read

- Whether every new test fails without its change: checked for 2298, 2310 and the 2305 worked
  examples; only skimmed for 2290, 2291, 2295, 2297, 2301 and 2306.
- `geodesic.rs` beyond its call sites; the bodies of `near_conformal.rs`, `new_zealand.rs`,
  `laborde.rs`, `micronesia.rs` and `polar.rs` (their worked-example tests were relied on).
- 2299's awkward-classes walk; 2302's `press_spool.rs` in full; 2303's witness tests; 2304's
  `merge.rs` body (reviews 2318 and 2374 cover it) and ADRs 3917, 3919; 2306's ADRs 3926, 3927.
- The per-host InHand and scroll wiring in GTK, Qt, viewer-ffi and the WinUI host (2297, 2300).
- 2310's `divide.rs` carrying of the barren figure, its census example, and the turn-gate A/B numbers.
- Every ADR's measured figure against a run.
