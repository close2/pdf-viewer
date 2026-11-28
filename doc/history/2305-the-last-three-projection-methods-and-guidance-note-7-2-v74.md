# Round 2305 — the last three projection methods, from Guidance Note 7-2 v74

Lane 3. Subject: A1114's v74, `doc/todo/79`'s rows 6, 10 and 17, and §12.10.4. ADRs 3921 to 3924.

- **Lambert Conic Conformal (1SP variant B)** (1102, v74 3.4.1.3). The 1SP cone of the natural
  origin's parallel, placed by a false origin; 8801 is read as the cone's parallel for this method
  alone. Its example through LTF2004(C), EPSG 9549, to the printed millimetre, intermediates
  included; mirrored south; φO = 0 refused, ±1e-6 rad beside it answer.
- **Azimuthal Equidistant** (1125, 3.6.3.3). The section names Karney 2013 and prints no formulas,
  so the paper's direct and inverse problems are written in `projection/geodesic.rs` (ADR 3922):
  Tables 2, 4, 5 and 6 to their printed digits, Table 3 to 1e-7° (radians input), the astroid start
  to Table 4. The Equi7 Europe example (27704) to the millimetre; all seven Equi7 systems round-trip;
  a reverse past the cut (σ12 > π) is refused, a kilometre either side of the antipode.
- **Local Orthographic** (1130, 3.6.6). Its example on the printed parameters, and through 10622
  (ftUS) to a decimetre, the Dataset's centre being 6 cm from the printed DMS. Refused behind the
  outline (89.9° and 90.1° of normal) and off the disc (a kilometre either side). The printed
  `D = 6343357.666` is the formula with its bracket closed early; the printed `Xg`, `Zg` follow the
  formula (ADR 3923).
- **v74 against 2019** (a Sonnet census of every built section, then each hunk read): no formula a
  built method evaluates changed. The sections are renumbered, and every citation in `geospatial/`
  follows by title. New examples became tests: LCC 2SP southern (3110), Albers 1 (3174) and 2. The
  RD New reverse input follows v74. Printed values v74's formulas do not give, 4.1.1's φ and Albers
  Example 2, are read in ADR 3924. `doc/md/IOGP-373-07-02.md` is v74 by `tools/spec-md.py`; the 2019
  extraction is kept as `IOGP-373-07-02-2019-09.md`.
- Ledger: 12.10.4 `partial` → `implemented`, 12.10 `partial` → `implemented`. ADR 3823's command
  counts 0 systems left. `doc/todo/79` done, `doc/todo/65` updated, A1114 owes none.

**Gates.** Over `-p pdf-model -p viewer-core -p conformance`: fmt 0; clippy 0 (after fixes);
`pdf-sandbox` 0; nextest 4350 run, 3 failed (two of this round's prose against the quotation and
frontier gates, one undeclared dispatch default), all fixed; `audit-diff` 0 expected; rustdoc
`pdf-model` 0; fuzz `--bins` 0 (`Method` gained variants); `cargo test -p conformance` 0, the three re-run inside it pass; launch first 101
(opt_demo.pdf `peak_anon_mib` 6.066 over 6.000, a band the post-merge train has missed on main at
6.008 and 7.008; this round touches no code it runs), then 0 (36 figures banded, 0 outside).

## Habit

When a revision is renumbered, map the old sections to the new ones by matching the two tables of
contents by title. Rewrite the citations in one scripted pass, and dry-run it first. Exclude any
line that names another standard. A number that both revisions use cannot be checked afterwards.
