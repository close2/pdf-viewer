# 6165 — A reversible JPEG 2000 component is read exactly by a patch to the owner's fork

Session 2745. Status: **accepted; stages 1 to 4 built — stage 2 the owner's push (A2246), stage 3 ADR
6581, stage 4 ADR 7053 on the owner's A2308, its five-component half waiting on the decoder**.
Context: the owner's A668 (3) (end §12.5.6.23's deep `JPXDecode` refusal), ADR 2470 (the writer,
and the decoder's `f32` as the bound), ADR 6069 (the remaining cost named), ADR 2102 and A514 (the
fork `close2/hayro` and its patches), ADR 1714 (one source for the three codecs), ADR 1371.

## Where `f32` enters, and what bounds it before that

Read in `hayro-jpeg2000` at the pinned revision `7e39af41`. For a reversible codestream:

| step | clause | where | carried in |
|---|---|---|---|
| bit-plane decoding | Annex D | `j2c/bitplane.rs` `Coefficient(u32)`, `CoefficientState(u8)` | a `u32`: 31 magnitude bits, a five-bit decoded-position field, `MAX_BITPLANE_COUNT` 32 |
| reconstruction | E-6 to E-8 | `Coefficient::reconstructed` | **`f32` from here**, times a step of 1.0 |
| inverse wavelet | F.3.8.1 | `j2c/idwt.rs`, SIMD `f32x8` | `f32`, `floor` on each lifting step |
| component transform | G.2 | `j2c/mct.rs` | `f32` |
| DC level shift | G.1.2 | `j2c/decode.rs` `apply_sign_shift` | `f32` |
| output | — | `ComponentData::samples() -> &[f32]`, palette through `f32` | `f32` |

Every step after the bit-planes is defined on integers, and `f32` makes each exact to 2^24 only.
Before any of it, `codestream.rs` refuses a component past 31 bits, so 32 to 38 are not read at all.
Measured: a 25-bit component read by the float path is off by up to 1 level, 31 bits by 95, 38 bits
by 12 267 (`compare` below).

## The options, priced

| option | size | confinement | against |
|---|---|---|---|
| **A. a patch on the owner's fork** | 23 files, +860 −174 lines with tests and fixtures | the same crate in the same sandboxed worker (principle 3), still `#![forbid(unsafe_code)]`, no new dependency | needs the owner to push it (Q2246) |
| B. the fork kept in-tree under its licence | A, plus 9 747 lines vendored | the same | every sweep, lint and citation gate reads it as ours; a second copy beside the `hayro-jbig2` of the same commit, which ADR 1714 keeps to one source |
| C. a reader of our own for the reversible subset | 5 000 to 6 000 lines: the subset still needs all of Part 1's syntax (tiles, five progressions, precincts, `PPM`/`PPT`, code-block styles, `RGN`, sub-sampling, the JP2 boxes) | a second JPEG 2000 decoder in the trust path | duplicates a decoder already validated against far larger corpora |

**A is taken.** The change lives where the bound is, the fork exists for exactly this, and the
drawing path keeps its float pipeline. It is the precedent's shape: A514 put three T.88 patches on the
same branch.

## Stage 1, built: `Image::decode_exact` (branch `quorra/reversible-integers`, outside the tree)

- Bit-plane coefficients come in two widths chosen per sub-band by E-2's bit-plane count: `u32`
  where 31 bits hold it, `u64` past that; the decoded-position field is six bits. **One width for
  both cost the 4800 × 4800 reversible image (`preblended_4800.j2k`) 29 % of its decode** (1 102 to
  1 423 ms, best of 30), so the narrow one stays. With two widths, measured later under a heavier load, the same image
  went 1 777 to 1 878 ms (5.6 %, best of 20) and a 182 × 85 one 33 to 22 ms: not shown to be
  free. The six-bit state field (`u16`) is the one widening left in the narrow path, and the next
  round measures it alone on a quiet machine before the pin (stage 3).
- `Image::decode_exact` carries a reversible component in `i64` through an integer twin of F.3's
  `2D_SR`, G.2's RCT and G.1.2's shift, and refuses a quantised or 9-7 component, or a reduced
  resolution, by name. The precision cap becomes Table A.11's 38; the float path's shifts by a depth
  go through `pow2i` on `u64`, so a deep component is drawn approximately instead of refused.
- Proof: 25-, 31-, 32-, 37- and 38-bit codestreams written by a widened `pdf-jpx-write` read back
  sample for sample; two OpenJPEG-written RGB files under the RCT (one level with tiles, five levels)
  read back as the pixels they were written from; across 34 OpenJPEG-written files (zero to six
  levels, all five progressions, tiles, offsets, code-blocks from 4 × 4) the exact path equals the
  float path rounded and the source pixels — four 16-bit files whose source PIL itself did not
  write are compared with OpenJPEG's own reading of them instead, and agree.

## A finding: 38 bits is one coefficient short

E-2 makes `Mb = G + εb − 1`; `Sqcd` gives the guard bits three bits (at most 7, Table A.28) and
`SPqcd` the exponent five (at most 31, Table A.29), so `Mb ≤ 37`. A 38-bit component's coefficient
after G.1.2 ranges over −2^37 to 2^37 − 1, and −2^37 — an unsigned sample of 0 at zero levels — has
no code. So the writer at 38 bits must refuse that coefficient by name, and a region cleared to the
domain's zero cannot be written at 38 bits unless the cleared value is another; that choice is
Q2246's second item. At 37 bits and below every integer has a code.

## The staged plan

1. **Built**: the patch, `doc/patches/hayro-jpeg2000-exact-reversible-decode.patch`, one commit on `7e39af41`
   (`git am` in a clone of the fork).
2. **The owner's**: push it to `close2/hayro` (Q2246); upstream may take it too.
3. **Next round**: pin the new revision; `pdf-sandbox` answers `Request::JpxWhole` from `decode_exact`,
   `MAX_PRECISION` 38 and a five-byte field past 32 bits; `pdf-jpx-write` takes `u64` samples with
   Table A.29's guard bits past 31 (`doc/patches/pdf-jpx-write-deep-components.patch`, which wrote the deep fixtures);
   `pdf-transform`'s refusal narrows to Q2246's answer; a 32- and a 38-bit decode → redact →
   encode → decode, red first.
4. **Built** (ADR 7053, the owner's A2308 option 1): the other half of the row's JPEG 2000 refusal, a
   deep raw codestream of two or five and more colour components with no colour box (ADR 2480), goes
   back as a raw codestream, as it came; five and more components wait on the decoder reading a
   bare codestream of that many (ADR 7053 §3). The row stays `departed` on the refusals ADR 7053 §3 names
   (`doc/questions/Q2357`).

## Consequences

- No code in the tree changes: the tree's decoder is the pinned revision until stage 2.
- §12.5.6.23 stays `departed`; its note names this ADR and the remainder.
