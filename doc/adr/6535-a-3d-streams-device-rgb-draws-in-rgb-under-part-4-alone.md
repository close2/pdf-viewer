# 6535 — A 3D stream's DeviceRGB draws in RGB under part 4 alone

Session 2791. Status: **accepted**. Context: ADR 6486 (the survey's `only_in_iso_32000_2`, and the
validator's part 2 rows passing over it), round 2785's record (left item 1), ADR 0947. Code:
`crates/pdf-archive-convert/src/default_rgb.rs` (`draws_in_rgb`, `prepare`). Test:
`default_rgb::tests::a_three_d_streams_device_rgb_draws_in_rgb_under_part_four_alone` (failed
first, at its part 2 assertion).

ISO 32000-2 Table 311 makes a 3D stream's `ColorSpace` the RGB space its artwork's colour values
are encoded in. ISO 32000-1:2008's Table 300 lists no such key, so in a file whose base standard
that edition is, the PDF/A-2 file, the name selects nothing, and the validator's part 2 rows pass
over the use. `draws_in_rgb` decides whether a `/DefaultRGB` answers anything, and it counted the
3D use at every target: a part 2 conversion whose only `DeviceRGB` was a 3D stream's, in which a
row naming no family failed for another family, would have written a `/DefaultRGB` that no failed
requirement asked for (ADR 0947). It now takes the target's part and counts the use under part 4
alone. The grey and CMYK readings are not reached: the survey records a 3D stream's space only
where it is `DeviceRGB`, the one family Table 311 admits.
