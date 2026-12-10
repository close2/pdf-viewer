# 2745 — The deep JPEG 2000 decode built on the fork, and the rest staged

2026-12-10, `pdf-viewer-lane3`, `round-2745` on main `c1db1f1d5`; ADR 6165, Q2246.

- **Where `f32` enters (ADR 6165).** In `hayro-jpeg2000` at the pinned `7e39af41`, a reversible
  codestream is integer through Annex D's bit-planes, in a `u32` of 31 magnitude bits, and `f32`
  from E-6's reconstruction on: the 5-3 lifting, the RCT, the DC shift and the output. The header
  refuses a component past 31 bits before any of it. The float path read the round's fixtures off
  by up to 1 level at 25 bits, 95 at 31, 12 267 at 38.
- **Priced and chosen.** A patch on the owner's fork (23 files, +860 −174 with tests), the
  fork in-tree (that plus 9 747 lines the gates would read as ours) or a reader of our own (5 000
  to 6 000 lines: Part 1's whole syntax). The patch, because the bound lives there.
- **Built, outside the tree.** `Image::decode_exact`, worked in `~/scratch/agent/r2745/`, and
  kept as `doc/patches/hayro-jpeg2000-exact-reversible-decode.patch`. **Failed first**: at `7e39af41` the
  32-, 37- and 38-bit fixtures are refused by the header and the 25- and 31-bit ones read wrong.
  After: ten unit tests pass; 34 OpenJPEG-written reversible files (zero to six levels, five
  progressions, tiles, offsets) read equal to the float path rounded and to their pixels.
- **Measured (principle 2).** One `u64` coefficient for every sub-band cost
  `preblended_4800.j2k` 29 % (1 102 → 1 423 ms, best of 30). Two widths, `u32` where E-2's count
  fits: 1 777 → 1 878 ms (5.6 %, best of 20, load higher than for the first figure); the `u16`
  state left in the narrow path is measured alone before the pin.
- **Finding.** E-2's `Mb` is at most 37 (Tables A.28, A.29), so a 38-bit coefficient −2^37 —
  the unsigned sample 0 at zero levels — has no code; the cleared value at 38 bits is Q2246 (2).
- **Trap**: a round cannot push, so a dependency patch is a question before it is a pin; and an
  encoder used to make test files is a second implementation whose own defects look like the
  decoder's — PIL's 16-bit save wrote four files unlike their source, and OpenJPEG's reading of
  them agreed with ours.

**Gates.** `final.sh` once, `-p pdf-jpx-write -p pdf-sandbox` (no crate in the tree changed; these
are the path the round owns), stamps equal: fmt 0; clippy 0; worker bins 0; nextest 0, 139 of 139,
audit difference 0 against 0; rustdoc 0; fuzz 0; Windows lint 0; conformance 100, 527 of 531 — four
of this round's own text (two scratch paths, the record's gates, a code path and a table caption in
the ledger note). Re-run after the fix and the patches moved into `doc/patches/`: conformance 0, 531 of 531.

**Ledger**: §12.5.6.23 `departed` before and after; its note names ADR 6165 and Q2246. No owner
audit file edited. **Left, in order**: Q2246's answer and the push; the pin and stage 3 (sandbox,
writer to 38 bits, the refusal narrowed, a 32- and 38-bit redaction red first); stage 4, the deep
raw codestream of two or five-plus components (ADR 2480).
