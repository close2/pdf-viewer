# 2776 — An image's samples are a `Vec` the display list shares

Lane 3, `round-2776` (`main` after 2768). Step 0 (two red `pdf-model` gates), then ADR 6349's step 1.

**Step 0.** `corpus`: `PDFBOX-3148-2-fuzzed.pdf`'s `/Verdana` refusal is now ADR 6366's
`ProgramNotDecoded` ("its data is not what A85's grammar admits"). A row in `a_font_refusal` reads
that cause alone as the file's (§7.4), the old "would not parse" row keeps the other three; a test
builds the sentence from `pdf_font::FontError` itself and holds a bound's refusal unplaced, and the
widget test's sentence is the one `variable_text.rs` writes now. `raster_golden`: the one moved page
is the same document, **reports only** (raster `6d1c…` and list `9118…` unchanged): ADR 6366's
rewording, not ADR 6367's CFF width as the brief supposed. Regenerated; one line moved. Then on
main: `corpus` 7/7, `drawn_while_read` 2/2; `pdf-archive-convert` 1171/1172, **not green** before any
edit: `photographed::a_run_in_a_stream_whose_filter_does_not_decode_whole_is_photographed` (lane 4's).

**Step 1 (ADR 6413).** `Image::data`, `ImageMark::samples` and raster's `ImageSpec::data` are
`Arc<Vec<u8>>`, no newtype: `Arc`'s identity, `get_mut`, `make_mut` and `Weak` are what the account,
the device caches, print-job's marks and the confined protocol's pools use, and its `Debug` prints as
`Arc<[u8]>`'s did, so the golden's list digests are the proof. The compiler found 43 files beyond
the three fields, in 11 crates. Copies closed: the DCT frame (`dct.rs`), the device-scale mask
raster, the confined viewer's wire samples, the video frame and controller bar; the short raster's
growth is `make_mut` + `resize`. An eager soft mask's plane stays `Arc<[u8]>` (it shares a field
with a stream's own bytes), so a DCT mask's frame is still copied — ADR 6413 says why.

**Evidence.** `resident_headroom`'s new `a_dct_frame_is_held_once` (2048² grey DCT frame, raster +
1 MiB): planted back, the old copy dies at `memory allocation of 16777216 bytes failed`; as built,
17 082 352 of 17 825 792 bytes. The witness GS-696257-0 (release survey, 4 threads, 3 runs):
1401/1373/1385 → 1402/1316/1409 MiB — **unchanged: the copy did not set its peak** (baseline frame,
11342 × 9938 × 3). Pixels: `raster_golden`'s raster and list digests (974), the GPU lanes' equality tests,
and `render_at`'s page 1 of `firefox_stamp`, `issue12706` and `issue14415`, looked at; the oracle gate, tier 3, not run.

**Walks and ledger.** Glyph walk 5 and page walk 1, 3, 5, 7 re-read whole: none states the samples'
storage; stamped. No ledger row moved (§7.4.8, §8.9.5, §8.9.6.2–3 stay `implemented`); no audit file edited.

**Gates.** `final.sh`, 13 crates, one stamp start to end: fmt 0, clippy 0, bins 0, Windows lint 0, doc 0,
fuzz 0, `corpus` 0, `raster_golden` 0 (974 held, 0 moved), `drawn_while_read` 0; `conformance` 100, 538/539,
on this paragraph's absence alone, then 0 with it, 539/539. nextest 101 with no test run (sccache's server
reset); alone on that stamp 100, 8304/8305: its one failure is step 0's above, `audit-diff`'s one `NEW`.

**Left, in order.** (1) ADR 6349 step 2: `Grey`/`Coverage` layouts, render-cpu first. (2) What sets
GS-696257-0's peak, by a heap profile. (3) The soft mask's plane and its DCT copy. (4) Steps 3–4.
