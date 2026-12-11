# 2773 — The rulings against the corpus read again, and a font's shown strings hashed while the walk runs

2026-12-11, `pdf-viewer-lane5`, branch `round-2773` (33e5286b3). The PDF/A validator lane. The brief
put the base after round 2771; this worktree's is before it, so `corpus.rs` is written as 2771 leaves
it (the `6-7-2-1-t01-fail-e` ruling gone), and a trial merge with `main` takes this side's hunk whole.

- **The rulings** (ADR 6389): the twelve `SpecAgainstTheCorpus` witnesses read again against the
  edition each part binds (ISO 32000-1 for part 2), the agreed errata and TechNote 0010. Nine kept;
  2b `6-2-5-t03-fail-b`'s sentence now cites ISO 32000-1 10.5.5.6 and Tables 130 to 133. 2b
  `6-6-4-t01-pass-b` is `AmbiguousSoTheirs`: whether a stated `pdfaid:amd` comes under section
  6.6.4's form sentence is undecided. 4e `6-2-4-3-t02-fail-a` is `SpecAgainstUs`: Table 311 and
  erratum #18 make a 3D stream's `DeviceRGB` a colour space section 6.2.4.3 governs (ADR 5859 item 5
  superseded). 2b `6-2-11-5-t01-fail-c`'s Type 3 ruling is retired: since ADR 5856 the file is
  failed under section 5.1, so it is no disagreement.
- **The key**: the table was keyed by file name, and part 4's `6-2-5-t05-fail-a` ruling settled
  part 2's file of that name, a rendering-intent test failed under 6.2.6. A ruling is keyed by folder
  and name now, and a sweep names each ruling no disagreement reached (two unit tests).
- **`note_shown`** (ADR 6390): a census over the thirty found 2.18 M look-ups into trees of 3 670
  strings on average. The walk hashes each font's strings and sorts them into `shown` once at its
  end; `SelectedFont` is unchanged. 80.15 G to 79.79 G instructions at part 4 (−0.45 %, three pinned
  runs each); all 4 385 × 6 reports byte-identical (1 188 897 lines).
- `doc/pdfa-blocking-issues.md`'s 3D row is ours now. No ledger row moved; no owner audit file
  edited; no stamped teaching stage reads a file changed here. ADRs 6391–6396 and Q2274 unused.

**Gates.** `final.sh`, its stamps equal: fmt, clippy, bins, the Windows lint, rustdoc, `gates_bins`,
`pdf-archive`'s corpus (no ruling unreached; 2771's `6-7-2-1-t01-fail-e` `missed` on this base) and
`archive_corpus` 0. Nextest 100, 1647 of 1649: `editions`' citation test (the rewrite dropped the
crate's one §10.5 citation, now restored in §10.5's words) and the converter's photographed run, red
here since round 2769 and round 2775's first item. Conformance 100: this paragraph unwritten.
`pdf-model`'s `corpus`, `raster_golden` and `drawn_while_read`, added under the rule, 101 each on this
base, which this diff cannot reach, and round 2776's first item. On the final source: fmt, clippy, the
Windows lint and conformance 0; nextest 1648 of 1649, failed 1 and expected 0 against
`expected-failures-current.json`, the one the converter's.

**Left, in order.** (1) Lane 4: `graphics/device-rgb-needs-a-default-a-blending-space-or-an-rgb-output-intent`
reaches a 3D stream's `DeviceRGB`, with the converter's answer. (2) Lane 4:
`metadata/identification-amendment-form` stops judging a stated `amd` or `corr` at part 2, with
`malformed_amendment_identifiers`. (3) `doc/pdfa-blocking-issues.md`'s `6-7-2-1-t01-fail-e` row,
stale once 2771 is in. (4) `read_names` where the survey hands over no lexing, 1.15 % of the part 4
report in this round's profile.
