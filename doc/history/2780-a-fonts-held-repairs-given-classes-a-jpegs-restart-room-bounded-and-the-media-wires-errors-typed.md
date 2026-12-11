# 2780 — A font's held repairs given classes, a JPEG's restart room bounded, and the media wire's errors typed

2026-12-11, `pdf-viewer-lane6`, branch `round-2780` (34150a8c5). The audit lane: ADR 6399's four held
repairs, 2387-Y05 and 2315-E12, each re-verified open on this base first (`HELD` holding `metrics.rs`
at 4; `restart_room` unclamped for a nonzero `Y`; the media decoders returning `Result<_, String>`).

- **Held repairs** (ADR 6445): `descriptor_flags` logs `font/flags-unusable` (§9.8.2: absent, which
  Table 120 does not permit, or no unsigned 32-bit integer); `vertical_extent` logs
  `font/descriptor-extent-implausible` (§9.8.1) where `measured_extent` rejects a stated pair;
  `Vertical::read` logs `font/dw2-malformed` (§9.7.4.1) for a present `/DW2` not of two numbers. The
  archive maps the first and last to section 5.1 and the extent to no row, its band being the
  reader's. `HELD` and `REVEALED` lose `metrics.rs`. Failing first: each test's log was empty. Left
  unclassed, with the cost in the ADR: an absent `/Ascent` or `/Descent`, and a positive `/Descent`
  (each would change the converter's refusals, another lane's crate).
- **2387-Y05** (ADR 6446): `restart_room` answers 0 for a grid past `MAX_PIXELS`, which the decode
  refuses. Failing first: a 65535 x 65535 frame recorded all 100 000 markers of its scan, and 16384 x
  16385 had room for 4 196 352. The finding's `min(mcus, MAX_SAMPLES / 64)` was not taken: it still
  records 96 MiB for a refused frame. 16384 x 16384 keeps its 2048 x 2048.
- **2315-E12** (ADR 6447), `pdf-media-worker`'s half: `WireError` (seven kinds over 63 sites),
  `Mp4Error` (`Truncated`, `Missing` and four kinds, every reader of `mp4.rs`) and `AacError` (eight
  structured variants), every message byte for byte; the worker sends each as its refusal's sentence
  and the host's `MediaError` keeps its shape. Failing first: `tests/typed_errors.rs` did not compile.
  A Sonnet subagent converted the sites under the ADR's fixed design; its diff was reviewed here.
- Teaching: the glyph walk's whole walk and Stages 2, 3 and 4 re-read whole against `metrics.rs` and
  `repair.rs`. Nothing false (the new classes reach a page as Stage 3's second voice says); stamped.

No owner audit file edited. No ledger row moved (§9.7.4.1, §9.7.4.3, §9.8.1 and §9.8.2 stay
`implemented`); `expected-failures-current.json` unchanged, its list already empty.

**Gates.** `final.sh` (`-p pdf-font -p pdf-archive -p pdf-sandbox -p pdf-media-worker -p pdf-model
-p pdf-archive-convert`, clippy with `conformance`, fuzz, and the gates-profile `corpus`,
`raster_golden` and `drawn_while_read`), one run on the final source, its stamps equal: fmt, bins,
windows, nextest (5957 passed, 57 skipped; failed 0, expected 0), doc, conf, fuzz, bins_gates,
corpus, raster_golden and drawn_while_read 0. Clippy 101 on `sccache` losing its server (os error
104, no lint in the log), 0 rerun alone; with this record `conformance` 0 (540 passed).

**Left, in order.** (1) ADR 6445's two extent departures, with the converter's fixtures. (2) 2315-E12's
rest: `sound.rs`, `wave.rs` and `confined-transport`'s `Malformed(String)`. (3) `HELD`'s files:
`pdf-colour`'s (`function.rs` 100, `icc.rs` 61 first), `cff.rs`, `variable_text.rs`. (4) Q023's E08 to E11.
