# 2344 — The ICC engine and the conversion routes, audited

A read-only round on main at `1acbe1ef0`; worked in the worktree `pdf-viewer-audit3`. Nothing was
built, run or fixed. The round read `pdf-colour`'s `icc.rs` against ISO 32000-2 §8.6.5.5, §8.6.5.8,
§8.6.5.9, §10.3 and §10.4.2, ICC.1:2022 and ICC.2:2023, and ISO/CD 18619 (2013). It covered the
parse, every tag type the engine reads, the intent and fallback rules, black point compensation,
the connection-space encodings, and the device-family order in `colour/parsing.rs`. The findings
are in [`2344-icc-engine-audit/findings.json`](2344-icc-engine-audit/findings.json), in review
2038's schema: **11 findings, 1 high, 4 medium, 6 low**. Seven are wrong colour on a page (I01,
I03, I04, I05, I09, and I02 and I08 where the alternate is substituted).

The ICC texts on this disk are held under a single-reader licence, so this review cites them by
clause and paraphrases them (ADR 0187). Quotation marks are used only for ISO 32000-2 and
`CLAUDE.md`.

Earlier work was checked so that nothing is filed twice. That covers review 2333 (K01 to K05, and
its "not read" list, which this round takes up), review 2308 (T01, T03, D01, D02, D04, on the CMYK
end-to-end test and the `DeviceCMYK` table), 2311-T08 (the BPC test bands), 2315-E02 and E03,
2327-H02 (profiles re-parsed per page) and 2320-L12, and reviews 2307 to 2343.

## Method

The standard came first. The round read ICC.1:2022 clauses 6.3.4, 8.10, 9.2.30, 10.10, 10.12, 10.13,
10.18 and Annexes F and G. It read ICC.2:2023 clauses 7.2.18 and 8.14, ISO/CD 18619 sections 4.2.1
to 4.2.3, and ISO 32000-2 §8.6.5.5 (Tables 65 to 67), §10.3 and §10.4.2 from `doc/md/`. Then it read
`icc.rs` lines 1 to 2450 by range, plus the test fixtures that bear on a finding. It also read
`colour/cie.rs`'s PCS helpers, the device-family order in `colour/parsing.rs`, `device_cmyk.rs`'s
header, and the ICCBased memo in `pdf-model`'s `content.rs`. Every finding has a hand trace or the
ICC's own arithmetic behind it. No subagent was used.

## What holds

- **Parse bounds.** The profile is capped at 16 MiB and the tag count at 1024. Every offset and
  length goes through `checked_add` and `get`, and no read indexes a slice. CLUT samples are capped
  at 4M per table, input channels at 8 (`mft`, `mAB `) or 3 (`mBA `), and `curv` entries at 2^17.
  Per-pixel work is bounded by 2^8 corners. No path panics on hostile bytes.
- **Curve types.** `curv` with zero entries, one entry (a u8Fixed8 gamma) and many entries, and
  `para` types 0 to 4, match ICC.1:2022 clause 10.18's five functions term for term. A sampled
  curve interpolates linearly.
- **`mft1`, `mft2` and `mBA `.** Each is laid out and read in the clause's order, with the last
  input varying fastest. The `mft` matrix is applied only to an XYZ input (clause 10.10), and
  the `mBA ` matrix-with-offsets and M curves are modelled. The 8-bit Lab encoding is the same
  in both versions, and the decoder treats it so.
- **XYZ encoding and the D50 white.** The u1Fixed15 XYZ code (0x8000 is 1.0) and the D50 values
  0.9642, 1.0, 0.8249 are right. The XYZ (D50) to linear sRGB matrix has Bradford folded in.
- **Absolute colorimetric.** It applies ICC.1:2022 clause 6.3.2.2's ratio of media white to PCS
  white. A display's white is fixed at the PCS illuminant, and BPC is forced off.
- **Black point compensation, source side.** It follows ISO/CD 18619 section 4.2.3's branches in
  their order: the output-capable CMYK route through `B2A0`, the CIELAB black, and section 4.2.2.2's
  vertex sets with the L* clamp at 50. The single scale and offset are section 4.2.6's, with the
  display's black at zero.
- **The order of routes for a device family.** `/DefaultGray`, `/DefaultRGB` and `/DefaultCMYK`
  come first (§8.6.5.6). §11.7.2's group redefinition comes next, then the output intent where its
  component count matches (§14.11.5). Device grey under a CMYK intent goes to the black ink alone
  (§10.4.2.3). Only then does the device space take the table that §10.4.2.1 ranks below §10.3.
  Review 2308 D01 and D02 cover that table.
- **Test values.** Most `icc.rs` tests take their expected values from the ICC's own arithmetic:
  the XYZ encoding, the interpolation midpoint, the compensation's scale and offset, and the media
  white ratio. The exceptions are I03's fixture, which encodes the misreading, and review 2308-T01.

## Findings in brief

- **I01 (high).** An `mAB ` tag with no CLUT (the B-curves-only shape) returns zero for every
  colour. The space draws black, or dark blue under a Lab PCS, and no report is made.
- **I02 (medium).** The M-Matrix-B and A-CLUT-M-Matrix-B `mAB ` shapes are refused, and so are the
  CLUT-less `mBA ` shapes. A v4 profile then falls to `/Alternate`, which §8.6.5.5 forbids.
- **I03 (medium).** An `mft2` table in a v4 profile decodes Lab with the v4 code. The ICC says
  lut16 always uses the legacy code, so greys pick up a -0.5 a* and b* cast.
- **I04 (medium).** A grey TRC under a Lab PCS is read as Y rather than L*/100, which draws the
  mid-tones too light.
- **I05 (medium).** A missing intent table falls back to `A2B1`, where ICC.1 clause 8.10.2 says
  `A2B0`. The same happens in the `B2A` direction.
- **I06 to I08 (low).** Silent acceptance: a table's shape not matched to the header, required TRCs
  read as linear, and iccMAX and other device classes taken as v4 against D50.
- **I09 (low).** The BPC round trip of a matrix profile whose black is not zero.
- **I10 (low).** A profile can hold up to about seven times its own bytes, and the ICCBased memo
  does not charge for it.
- **I11 (low).** Multilinear CLUT interpolation is not documented as a choice the standard leaves
  open.

## Precision, stated

I03's error is computed, not measured. It is 0.39 % in L* at white and -0.498 in a* and b* at
neutral, which is about one sRGB level at white and a hue shift a ΔE reading would see. I04's is
computed too: TRC 0.5 gives sRGB 188 against 119. No pixel was rendered, because the round built
nothing (trap 1 belongs to the fix rounds).

## Not read

The simulated press (`colour/press.rs`) was read only as far as its bounded caches: eight
presses, seventeen samples a side, fourteen RGB routes. `rgb_route.rs`, `grey_route.rs`,
`inks_profile.rs` and `ink_search.rs` were not read. Neither was the GPU side of the cube sampling,
nor the destination side of ISO/CD 18619 (section 4.2.5's LUT destination), which this tree has no
LUT destination to run. `pdf-transform`'s archive uses of `Profile::parse` were also left unread.

## Fix groups, in order

1. `icc-lut-stages` — I01, I02.
2. `icc-encodings` — I03, I04.
3. `icc-intent-precedence` — I05.
4. `icc-header-and-required-tags` — I06, I07, I08, through the one repair channel (ADR 3477).
5. `icc-round-trip` — I09.
6. `icc-memory` — I10, measured first.
7. `docs` — I11.
