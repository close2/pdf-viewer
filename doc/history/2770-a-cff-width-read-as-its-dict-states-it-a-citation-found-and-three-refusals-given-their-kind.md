# 2770 — A CFF width read as its DICT states it, a citation found, and three refusals given their kind

2026-12-11, `pdf-viewer-lane6`, branch `round-2770` (23c74319e). The audit lane: Q022's 2314-T01 and
T02 and Q023's 2315-E03, E04, E06 and E07, each re-verified open on this base first.

- **T01** (ADR 6367): the expected 495 was `read-fonts`' floor (it floors `nominalWidthX` and
  `defaultWidthX`, as FreeType does). Failing first: a 4.5 operand under 495.5 read 499.5, a 250.5
  default read 250. The reader now takes the operand alone from `ps::cs::evaluate` and adds the
  Private DICT's numbers; the writer states a fractional difference as a 16.16 operand. Whole-number
  programs read and write as before; the round trip under 495.5 reads back 500.
- **T02**: page 1062 states only NaN and the infinities. XFA 3.3 page 114 says an unqualified
  reference fails when it reaches the root unmatched, and page 416 that a script referring to an
  object that does not exist raises an exception, at which FormCalc stops; page 1061's null rule is
  about null-valued operands. The test's comment and the raising arm cite those pages; no change.
- **E04** (ADR 6366): `FontError::ProgramNotDecoded { name, key, refusal }`. Failing first: a deflate
  past a 64 KiB bound came back `Malformed`. The substitute route and `program_unparsed` take the new
  variant where they took `Malformed`, so neither the drawn substitute nor the PDF/A fonts row's
  population moves; that row's sentence no longer says such data "decodes whole".
- **E06** (ADR 6368): `TimeKind::RevocationNotSearched { why: Unsearched }`. Failing first: a list of
  100 001 entries, the leaf's serial after them, gave the times of a list naming nobody. The viewer's
  times sentence states it.
- **E07** (ADR 6365): every `StreamRefusal` is recorded with its words. Failing first, by a planted
  copy of the old arm: `/Filter 5` gave 0 findings; now 1 for each of three causes.
- **E03** not started: `pdf-colour` has no repair channel, so a logged repair needs E02's ADR placing
  it in ADR 3477's population, and a typed refusal changes `matrix_of`'s callers in `pdf-model`.
No owner audit file edited. No ledger row moved (§9.9 stays `implemented`).

**Gates.** Before `final.sh`: `pdf-font --lib` 521 passed; the targeted `pdf-signature` 2 and `pdf-archive`
5 passed; twelve conformance targets 0 but `teaching` 101, eleven stages of two walks re-read whole
against the diff (nothing false) and stamped, then 0. `final.sh` (the five as `-p`): fmt, bins,
nextest, doc, conformance and fuzz 0; nextest 2676 passed, 11 skipped, failed 0 and expected 0
against `expected-failures-current.json`. Clippy 101 and the Windows lint 101, both the new E04
test's `field_reassign_with_default` and 1 MiB stack array; re-run on the final source, fmt,
clippy, the Windows lint, `pdf-font`'s nextest (545 passed) and its rustdoc 0.

**Left, in order.** (1) 2315-E02's ADR, then E03 on it. (2) Q023's E01 and E05. (3) Q022's 2313-S01
once round 2764b releases `raster-gpu`. (4) `read-fonts`' floor reported upstream, if the owner wants.
