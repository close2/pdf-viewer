# 3976 — A grey profile's curve under a Lab connection space is lightness

Session 2351. Status: **accepted**. Context: review 2344 finding I04; ICC.1:2022 clause 9.2.30 and
Annex F.2 (cited, not quoted, ADR 0187).

`Profile::connection` read a `grayTRC` value as relative luminance Y and scaled D50 by it, before
the branch that decodes a Lab connection space. Annex F.2 says the curve's output is the PCS's
achromatic channel from 0 to 1, multiplying the PCS white's value in the encoding the header
names; under PCSLAB that is L\* = 100 × value with a\* = b\* = 0. A curve value of 0.5 was drawn as
Y 0.5 (sRGB 188) where the profile states L\* 50, Y = ((50 + 16) / 116)³ = 0.1842 (sRGB 119).

**Decision.** Under PCSLAB the curve's value is L\*/100 and goes through CIE lightness's inverse;
under PCSXYZ it is Y, as before. Matrix and curve profiles are unchanged: Annex F.3 confines that
model to PCSXYZ.

Test: `icc::stage_tests::a_grey_curve_under_a_lab_connection_space_is_lightness`.
