# 2757 — A font's repairs said on its pages, the page walks charged, and the reservation gate

2026-12-10, `pdf-viewer-lane6`, branch `round-2757` (38a646f5f). The audit lane: 2194-T04's report
half, 2498-R01's N13 and 2498-R03's C7.

- **2194-T04** (ADR 6261): `LoadedFont::repaired` is every class logged while the font was loaded,
  gathered by `repair::logged_by` around `load` and `metrics_only` — `noted` feeds a thread-local
  set, since the document's log is shared by every thread and keeps one entry per class and site.
  `Interpreter::say_font_repairs` says them into `Interpretation::repaired` where the page's other
  font notes are said, so once a page a font, fresh or from the cache that outlives the page; the
  `/ToUnicode` bound and the unreadable program stay in the words the page already has for them.
- **2498-R01's N13** (ADR 6262): the linearizer's walks all keep entered-sets; what was unbounded
  was §F.3.7's page walks together. `place` charges the objects a page's walk enters that an
  earlier page's walk entered, and past `PAGE_WALK_REENTRIES` (2^22, a choice, argued) refuses
  the output as `LinearizeError::PageWalksPastAllowance`. Argued off `Walk`: it keys on
  `ObjectId`, recurses and cuts at a depth, and the linearizer must place every object.
- **2498-R03's C7** (ADR 6263): `conformance` `reservation_census`. Length arithmetic passes by
  syntax; the 77 other `with_capacity`/`vec![_; n]` sites are listed in `READ` with their reading
  (40 bounded, 27 length, 7 written, 3 constant), keyed by file and size, stale entries failing.
  No declared count is reserved before its bound, so it holds at zero. The census was a Sonnet
  reading of 105 sites, three of its bounded readings checked by hand.
No owner audit file edited. No ledger row changed (§9.6.2.1, §9.9, §9.10.3, F.3, F.3.7, F.4 stay
`implemented`).

**Plants.** T04: two pages selecting a font whose `/Widths` holds a name said `[[], []]`. N13:
three pages sharing five objects re-entered them ten times, and a figure of nine refused nothing.

**Gates.** `final.sh`, `-p pdf-syntax -p pdf-font -p pdf-model`, with fuzz (`LinearizeError`,
`LoadedFont` changed), clippy of `conformance` (the census) and the Windows lint: fmt 0, clippy 0,
bins 0, nextest 0 (4577 passed, 25 skipped; audit-diff failed 0, expected 0), doc 0, conf 100,
fuzz 0, clippy-conf 0, windows 0. Conf: `repair_census` named two defaults my edits moved past
their markers (marked), and the stamps named seven stages, re-read whole and stamped: the page
walk's 3, the form walk's 5, the selection walk's 1, the glyph walk's 1 to 4. Conformance rerun on
the final source: conf 0 (537 passed).

**Trap.** A reformat moves a line out of a census's window: a `record_repair` renamed `noted`
outgrew the line, `rustfmt` split it into five, and a default below it lost the class it stood beside.

**Left, in order.** (1) R06's Y07 worker half (waits on `hayro-jbig2`). (2) The reservation
census's other shapes (`reserve`, `resize`, `repeat(_).take(n)`) if one is found.
