# 2807 — The reference cache keyed by the machine's fonts, and three oracle tables read on the shipped press

2026-12-11, `pdf-viewer-lane7`, branch `round-2807` (ed6c64992). The three items ADR 6581 left (ADR 6661).

- **The key** (`tools/pdfref/src/font_set.rs`, `cache.rs`): a SHA-256 over `fc-list`'s font files
  by path, length and modification time and `fc-conflist`'s lines with each file's contents, once
  per walk (`OnceLock`), in every reference's key. Reading the fonts' bytes was measured as the
  alternative: 0.7 s for 130 MB against about 0.1 s. No fontconfig, no caching. Tests: two font sets
  give two keys and two digests, one set gives one. The first walk after it missed on 6829 of 6836
  renders, as intended: old entries are unreachable, not wrong.
- **The tables**, each derived from `CMYK_CORNERS` and then compared with our raster: the 125
  points (corners equal ours on the four squares, within one on the band; ours now 12 from
  `poppler` and 47 from the profile camp, three presses where the swatch made two camps);
  `cmykjpeg.pdf` (the corners over the decoded samples average (132.78, 137.16, 142.23) over the
  image, ours (132.75, 137.00, 142.05); six pairs measured again, and ours is no longer nearer
  `mupdf` than `poppler` is, which the note now says); `visibility_expressions.pdf` (both §7.5.6
  variants rebuilt, the second's `rg` derived from the corners; `/VE` 0.024 of the differing
  fraction, the press 4.413, edges 1.922; the gate line the walk's).
- **Stage 4** is `doc/questions/Q2308`: §7.4.9 limits PDF's JPX to the baseline plus CMYK and
  CIEJab, I.5.3 requires a colour box, and none describes two or five-and-more channels. §12.5.6.23
  stays `departed`.

No owner audit file edited; `expected-failures-current.json` unchanged. Ledger: §12.5.6.23
departed → departed.

**Gates.** `final.sh` over `pdfref`, its dev-dependents `pdf-model`, `pdf-transform` and
`viewer-core`, and conformance, with `audit-diff`, fuzz, the oracle walk and, at the gates profile,
`corpus`, `raster_golden` and `drawn_while_read`; one run on the final source, stamps equal: fmt,
clippy, bins, windows 0; nextest 100 (5422 passed, 33 skipped; failed 2, expected 0, both
conformance's); audit-diff, doc, fuzz, oracle and the three corpora 0; conf 100 on the same two:
this paragraph's placeholder, and this record and ADR 6661 naming a scratch directory for the
tables' scripts. Both fixed in these two files alone; conformance alone rerun on them, exit 0.

**Left, in order.** (1) Q2308's answer, then stage 4 built on it.

Trap: a key that cannot see a font install is a stale render waiting to happen; fontconfig's own
answer is the input, read once per walk.
