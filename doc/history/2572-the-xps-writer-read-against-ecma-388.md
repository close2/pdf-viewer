# 2572 — The XPS writer read against ECMA-388

2026-12-06, `pdf-viewer-lane5` on main at `4e21ed214`. `print-job`'s XPS writer, built clause by clause
in rounds 2531–2566, read whole against ECMA-388's producer requirements for the first time.

- **The review**: `doc/reviews/2572-the-xps-writer-against-ecma-388.md`, one row for each of the 252
  requirements binding a producer or the package (transcribed by script from the standard's text,
  every row judged here): 102 met, 12 broken, 138 not reached. Clause 18's consumer rules were read
  for where they draw a figure otherwise than §8.5.3 paints it — check 3 renders the read-back with
  the oracle and cannot see those, so findings 1 to 3 all passed it.
- **Fixed, each test failing first** (`tests/rendering_rules.rs`, `runs.rs`, `figures.rs`):
  1. a fill of no area printed nothing (section 18.1.4): now its subpaths with area plus
     `split_collapsed_fill`'s pixel marks (ADR 4781);
  2. a stroked subpath of no length printed a dot or square §8.5.3.2 does not paint (section
     18.6.8): now `split_degenerate`'s split, a round cap's circles filled (ADR 4782);
  3. a zero-length stroked segment — `m l l l l h`'s `Z` — cut a mitre to limit 1 (section 18.6.7.3,
     [S4.1]): stroked figures state none (ADR 4783);
  4. a run past Table 18–1's 5 000 glyphs: runs end there (ADR 4784);
  5. the job's ticket followed its sequence ([S10.2]): written before it (ADR 4785).
- **The reader** refused nothing for a damaged local header; finding 5's order exposed it through
  `read_back.rs`' damaged-package test, and it now checks each header against its directory record
  (ADR 4786).
- **Left**, in the review's order: dash arrays past Table 18–1; empty tickets [S10.4]; `ContentBox`;
  core properties; [S4.1] in fills; two deliberate part-name departures.
- **Windows**: CI's print loop prints none of findings 1 to 3's constructions; a fixture of a
  zero-height rule, `m h S` under each cap and a thick mitred `m l l l l h`, printed and read back,
  is what would show them.
- **Ledger**: no row moves (ECMA-388 is not ledgered).

**Gates.** Over `print-job print-windows viewer-core viewer-ffi viewer-confined`: fmt 0, clippy
`-D warnings --all-targets` 0; msvc clippy of `print-job print-windows` 0; `platform-check.sh --lint
x86_64-pc-windows-gnu` 0; the three workers' `--bins` 0; nextest `-j 8 --lib --bins --tests` 1 179 of
1 179 (manifest: none); rustdoc private 0 (after unlinking a private item); `fuzz` not owed (no
public type changed); conformance 0 (its records test after this paragraph was written).
