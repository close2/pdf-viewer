# 2407 — An archive's colour default draws what the reader saw, or says what it lost

Round 2407, in the worktree `pdf-viewer-lane3`, on main at `93dc95517`. It fixed review 2390's
Q01, Q02 and Q03 (the archive's colour remedies drew the output differently and said "stated").
Each fix has a test that failed with the fix reversed and passes with it. ADRs 4065 to 4067.

- **Q01** (ADR 4065): at part 2 a `DeviceCMYK` mark beside an RGB intent takes the inks' `ICCBased`
  `/DefaultCMYK` as part 4 does (`prepare.rs`, `supplied_cmyk::Reach` now a struct); the `DeviceN`
  default of §10.4.2.5's formula is written only where that cannot be, as the new loss
  `cmyk-by-formula`, which `state-every-loss` takes and the other shipped profiles refuse. A
  supplied press at part 2 now goes through part 4's decision and names its overprint-mode cost.
  Test: `drawn_through_the_intent.rs`'s
  `a_page_painting_device_rgb_and_device_cmyk_draws_as_its_source_at_part_two` (red: 115 levels).
- **Q02** (ADR 4066): `pdf-colour` writes `data/icc/quorra-srgb-grey.icc` (a v2.2 `mntr`/`GRAY`
  profile, `kTRC` = sRGB's decoding; drawn within 0.5 level of the device grey), and beside a CMYK
  intent the conversion adds, a file painting `DeviceGray` takes it as an `ICCBased` `/DefaultGray`
  (`archive/default_gray.rs`, `Answer::GreyUnderAnyIntent`). Withheld where grey may composite in
  four components (a CMYK group, a soft mask's among them), where the grey row's sentence says the
  greys move. Test: `a_grey_beside_a_cmyk_intent_draws_as_its_source`, every shipped profile (red:
  `0 g` drew (28, 27, 26) under `as-if-printed`).
- **Q03** (ADR 4067): `output_intent_sentence` chooses on family and source; a supplied RGB or
  grey profile says the drawing moves wherever it differs from sRGB. Tests:
  `an_rgb_intent_the_operator_supplied_says_the_drawing_moves_where_it_does` (Adobe RGB primaries)
  and `a_grey_intent_..._where_it_does` (a linear grey), red with the old rule.
- Four older tests stated the retired decisions and now state the new ones; the ledger-cited
  `a_device_cmyk_page_under_part_two_gets_the_devicen_default` forces the formula by an OPM 1 mark.
  veraPDF 1.30.3 `--flavour 2b`: both fixtures converted under `as-shown` compliant, 0 rules failed.

Ledger: §8.6.5.6, §10.4.2.2 and §10.4.2.5 were `implemented` and stay so; no row moved.

Left: Q04 to Q06; the withheld `/DefaultGray` is a moved grey stated in words, not a loss.

**Gates.** Over `-p pdf-colour -p pdf-transform -p pdf-archive -p conformance`: fmt 0; clippy
`-D warnings --all-targets` 0; `cargo build -p pdf-sandbox --bins` 0; nextest `--lib --bins
--tests` under `xvfb-run -a` of those and the reverse dependents `pdf-vfs`, `viewer-core`,
`viewer-host`, `viewer-ffi` 0 (3618 passed, 42 skipped; nothing against
`expected-failures-current.json`); rustdoc `-D warnings --document-private-items` of `pdf-colour`
and `pdf-transform` 0; `cd fuzz && cargo check --bins` 0; `cargo test -p conformance` 0 (487). Behind the lock: `archive_corpus` 0 (8 passed), `pdf-archive
--test corpus` 0; `tools/state.sh launch` 0 (37 figures banded, 0 outside).
