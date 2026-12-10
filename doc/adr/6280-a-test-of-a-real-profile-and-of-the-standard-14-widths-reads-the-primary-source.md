# 6280 — A test of a real profile, and of the standard 14 widths, reads the primary source

Session 2759. Status: **accepted** and **built**. Context: CLAUDE.md principle 5 (a test's expected
value is derivable from the specification, and says from where); ISO 32000-2 §9.6.2.2, Table 109;
ICC.1; ISO/CD 18619 (2013) sections 4.2.3 to 4.2.7; IEC 61966-2-1; review 2308 findings T01 and
T02. Code: `tools/cmyk-profile-derivation.py`; `crates/pdf-colour/src/icc.rs`
(`a_real_cmyk_profile_is_what_its_own_tables_give`); `crates/pdf-font/src/standard_metrics.rs`
(`every_table_is_its_afm_file`, `afm_widths`, the module's provenance).

## T01 — the profile's own tables

The one end-to-end test of a real CMYK profile (`bug886717.pdf`'s, `lut8Type`, Lab PCS) took its
seven colours from other evaluators and allowed two levels. `tools/cmyk-profile-derivation.py`
now evaluates the profile from the standards, in double precision, and was written apart from
`icc.rs`: it read the Rust only to learn which steps to take, the intent, the black-point branch,
the adaptation. Each step is implemented from its clause: `A2B1`'s tables, the 4-D CLUT
interpolated over its 16 corners, the 8-bit Lab encoding to D50, ISO 18619 section 4.2.3's black
for an output-capable CMYK source (Lab black through `B2A0`, then `A2B1`), sections 4.2.6 and
4.2.7, Bradford to D65 derived from IEC 61966-2-1's primaries and white, and the sRGB encoding.
Six of the seven patches equal the old numbers. The black patch's red is derived as 27.509, so 28
where the old table said 27.

**Every channel is exact but that one, which is allowed ±1**, because it lies 0.009 above a
rounding boundary. That is closer than `icc.rs`'s single precision and its folded matrix (held to
1e-3 by `a_folded_matrix_equals_adapting_then_converting`) can place a value. The evaluator
draws it inside the band. The derivation found no step where `icc.rs` departs from the
clauses.

## T02 — the AFM files

`known_widths_are_what_the_specification_says` called nine pdf.js-derived numbers the
specification's. The "independent" check read Ghostscript's URW clones and skipped silently where
they were absent. Both are replaced by `every_table_is_its_afm_file`, which reads Adobe's Core 14
AFM files in `data/standard-fonts/afm/` (ADR 1916). For every face, it asserts each `C`/`WX`/`N`
line's width and the equality of the two glyph sets, so the table is held in both directions. It
reads all four Courier files, so `width`'s one number and its borrowed glyph list are proved.
The test's comment cites §9.6.2.2 for the names and Table 109's "optional in PDF 1.0-1.7 for the
standard 14 fonts" for why widths are the processor's to know. It does not quote §9.6.2.2's
"shall be available", which Errata Collection 3 strikes. Planted: Helvetica's `space` at 279
fails it, naming the file and the glyph. The module now names the AFM files as the primary source.
pdf.js's `metrics.js` stays named as the transcription's history.
