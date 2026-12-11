# 2766 — A date quoted from its clause, two expected values derived, and the retired sentence held

2026-12-11, `pdf-viewer-lane6`, branch `round-2766` (2fea63776). The audit lane: queue Q021's
2311-D01, T01, T03 and 2312-A10, and Q019's 2307-S09, each re-verified open on this base.

- **D01** (ADR 6333): "the value of either the hour or the minute after Z shall be 0" is in no
  held text. §7.9.4's own words replace it: `HH` and `mm` are "the absolute value of the offset
  from UT", and NOTE 3 puts zero offsets after `Z`. The comment's grammar ended in PDF 1.7's
  apostrophe and so did `filing::pdf_date`'s output; it now writes `D:YYYYMMDDHHmmSSOHH'mm`
  (NOTE 2; pdf-issues 636 closed as "The spec is clear"). Six pins moved, one in the C teaching
  program `open_a_page.c`; the §7.9.4 row names the writer and its test.
- **T01**: the control asserts §11.3.3's 0.625 at the half-covered edge, §10.5 applying nothing.
  Planted first: a quarter-pixel shift of `surface.rs`'s page matrix drew 0.435; the old identity
  passed it, the new assertion failed. A shift of `ToDevice::of` moved nothing (not that seam).
- **T03** (ADR 6335): 154 is derived. The round trip is the identity (blue 152.998), and the
  group's eight-bit inks bring blue back at 153.53. One test computes it from the public
  conversions, and the four assertions use its constant.
- **A10** (ADR 6336): `comment-history.py` counts sessions only, so the gate's own reader counted
  251 lines; a Sonnet census read each, 223 history. A ratchet: `retired_sentences.rs`, sixteen
  shapes, 24 lines named as not history, 156 files held with `==`, the reader moved from
  `round_numbers.rs` to `test-support/comment_text.rs`. Calibrated by a fixture and by one planted
  line in `viewer-host`, named. "no longer", "was wrong", "this sentence": 10, 9, 4 of 20 history.
- **S09** (ADR 6334): the premise did not hold. `ipp` bounds every value (1023 octets, a name 255)
  before its `as u16`, and RFC 8010's length is a `SIGNED-SHORT`. Failing first instead: a title
  over 255 octets failed the whole job as the printer's refusal, and a 1024-octet address was
  taken. The title is cut at a character (RFC 8011 §5.1.3); the address is refused by name.
No owner audit file edited. §7.9.4 stays `implemented`, no other row moved.

**Gates.** Before `final.sh`: clippy over the five crates and conformance 0; `retired_sentences` 2
passed, `round_numbers` 5, `print_submission` 10, the touched `colour_suite` modules 20, the
teaching stamps 1. `final.sh` (the five as `-p`): fmt, clippy, bins, doc, fuzz 0; nextest 0, 5039
passed, 34 skipped, failed 0 and expected 0 against `expected-failures-current.json`. Three red,
re-run on the final source: conformance's clippy 101 (twenty needless raw-string hashes in the new
gate), then 0; conformance 100 (ADR 6336 named a scratch path), then 0, 539 passed, and fmt 0; the
Windows lint 101 in `viewer-ui`'s `window_stages` (Unix-only `x_lock.rs`; main fixes it after this
base), with `--keep-going` those four errors alone, its rustdoc 0.

**Left, in order.** (1) The 223 retired sentences rewritten as what is, a crate per round,
`pdf-model` first, each argument moved to its ADR (ADR 1023 section 5). (2) Q022: 2313-S01,
2314-T01, T02. (3) Q023: 2315-E01 to E07. (4) 2312-A02's step 5 stays where its brief put it.
