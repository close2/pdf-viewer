# Q2246 — May the exact JPEG 2000 decode go onto `close2/hayro`, and what does a 38-bit region clear to?

Asked by round 2745, which took A668 (3) — end §12.5.6.23's deep `JPXDecode` refusal (ADR 6165).
Meanwhile §12.5.6.23 stays `departed` as its note states.

## 1. The patch

The bound is the decoder's: `hayro-jpeg2000` carries every sample in an `f32`, exact to 2^24, and
refuses a component past 31 bits. The round wrote `Image::decode_exact`, an integer path for
reversible components to Table A.11's 38 bits, as one commit on the fork's `quorra/t88-patches` tip
(`7e39af41`), the way A514's three T.88 patches went there. It is
`doc/patches/hayro-jpeg2000-exact-reversible-decode.patch`, which `git am` applies to a clone of the
fork at that commit. A round may not push. The choices:

1. **Apply and push it to `close2/hayro`** (recommended); the next round pins its revision and builds
   stage 3. Offering it upstream as well is the owner's to decide.
2. Let a round push it.
3. Keep the fork in the tree under its licence instead (ADR 6165 option B: 9 747 lines the gates
   would read as ours, and a second copy beside `hayro-jbig2`).

## 2. The value a 38-bit region clears to

ISO/IEC 15444-1 E-2 gives at most 37 magnitude bits (seven guard bits, a five-bit exponent), so a
38-bit component's coefficient −2^37 has no code: the unsigned sample 0 at zero decomposition levels.
A redaction clears the region to the domain's zero, so at 38 bits it cannot be written back. The
choices:

1. **Clear a 38-bit component to 1 instead** (recommended): 2^−38 of the range away, nothing of the
   destroyed content in it, and said in the removal's report. Samples outside the region that are 0
   still refuse the page by name.
2. Keep 38-bit components refused, and end the departure at 37 bits.
