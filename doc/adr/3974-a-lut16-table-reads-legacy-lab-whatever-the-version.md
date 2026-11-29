# 3974 — A `lut16Type` table reads legacy PCSLAB whatever the profile's version

Session 2351. Status: **accepted**. Context: review 2344 finding I03; ICC.1:2022 clauses 6.3.4.2
and 10.10 (cited, not quoted, ADR 0187).

`parse_mft` chose the legacy sixteen-bit PCSLAB encoding only where the header's major version was
below 4. Clause 10.10 says a `lut16Type` table encodes PCSLAB on its PCS side in the legacy form of
Tables 42 and 43, retained for version 2 compatibility, and clause 6.3.4.2's NOTE 3 names it one of
the only two tag types that do. In a version 4 profile every colour through such a table was off:
`0x8000` read as a\* and b\* -0.498 rather than 0, a faint cast on every grey, and `0xFF00` as L\*
99.61 rather than 100, in both directions. A test fixture's comment stated the misreading.

**Decision.** The encoding is the tag type's: `lut16Type` reads legacy PCSLAB, `lut8Type` and the
version 4 types the modern one (the eight-bit encoding is the same in both versions). The header's
version decides no encoding, so `Profile`'s `version_4` field and its plumbing through
`parse_lut`, `lut_of` and `from_pcs_tables` are removed rather than left unused.

Tests: `icc::stage_tests::a_lut16_table_in_a_version_4_profile_reads_the_legacy_lab_encoding`,
`a_lut16_from_cie_table_in_a_version_4_profile_reads_the_legacy_lab_encoding`.
