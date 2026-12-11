# 2801 — A paint split by its lane, and no restriction heading says a verb is missing

2026-12-11, `pdf-viewer-lane6`, branch `round-2801` (406108143). The audit lane: review 2315's E17
remainder and E16, review 2316's R10 to R12, each re-verified first.

- **2315-E17, the rest** (ADR 6613), **premise held**. `raster-gpu`: `PaintLane` splits a `Paint`
  once, `rare_paint` takes a `NonSolid` and `function_geometry` a `FunctionPaint`, so neither has an
  arm to refuse; `encode_fill`'s solid arm moved to `fill_solid_lanes`; `WindingTexture::view_for`
  answers through `Option::insert`. `quorra`'s opening join has two arms, the second
  `say_the_opening_stopped`: the sentence held in `App::refused` and the window up (ADR 0564).
  Failing first: the headless test panicked at the old `.expect`; the two `raster-gpu` tests did not
  compile against the old types, since no input reached the three branches.
- **2315-E16** (ADR 6614, Q2302), **premise held, switch not made**. A census of `main` in a private
  target, `--lib --bins` then `--all-targets`: `indexing_slicing` 1 296 non-test sites and 5 043 in
  tests, not started; `unreachable` 51 (three removed above, three non-test left, 45 in tests), with
  no test exemption and five sites in four owner audit tests. Q2302 asks for both.
- **2316-R10** (ADR 6615), **premise held**: every window's `Command::Archive` asks `Assemble`. `INERT`,
  `inert` and `Row::Operation`'s `note` are removed, and GTK, Qt, the C ABI and `quorra`'s chrome show
  the word alone. Test: `every_operation_heads_its_levels_in_both_scopes`, replacing the note's.
- **2316-R11** (ADR 6615), **premise held**: `pdf_model::restriction` states where `Extract` is asked
  and how Table 22's assistive-technology carve-out is answered; `grep "batch tool's"` there is empty.
- **2316-R12**, **premise held, not built**: `quorra-transform`'s `policy` still parses one `Level`;
  the plan is ADR 6615's last consequence. R05 not reached.
- Teaching: the form walk's Stages 2 and 3 and the copy walk's Stage 3 re-read whole; nothing in them
  rests on the join or the `Extract` paragraph; stamped. `viewer_core::RestrictionPolicy`'s comment
  (`Print` and `Assemble` as `pdf_transform`'s verbs) is as stale, and left: seven stages stamp its file.

No owner audit file edited. No ledger row moved; §7.6.4.1's note named `inert` and said no window
assembles, and now names `Command::Archive`. `expected-failures-current.json` unchanged, list empty.

**Gates.** `final.sh` (`-p raster-gpu render-raster viewer-ui viewer-host viewer-gtk viewer-qt viewer-ffi
pdf-model viewer-accessibility viewer-confined viewer-device pdf-archive-convert`, with `audit-diff`,
`pdf-model`'s three gates-profile tests and `fuzz`), one run, its stamps equal: fmt, clippy, bins,
windows 0; nextest 0 (7204 passed, 68 skipped); audit-diff 0 (failed 0, expected 0); doc, `corpus`,
`raster_golden`, `drawn_while_read`, fuzz 0; conf 100 on this record's placeholder and §7.6.4.1's
note naming `inert`, and conformance rerun whole after both changed: 0.

**Left, in order.** (1) Q2302's answer, then the `unreachable` switch (ADR 6614) and `indexing_slicing`
as answered. (2) 2316-R12, then R05. (3) `RestrictionPolicy`'s stale paragraph, with its seven stages.
(4) Q2296's E14 family, waiting since round 2795.
