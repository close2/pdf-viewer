# 3973 — Every shape a version 4 lookup table may take is evaluated

Session 2351. Status: **accepted**. Context: review 2344 findings I01 and I02; ISO 32000-2
§8.6.5.5, Table 65; ICC.1:2022 clauses 10.12 and 10.13 (cited, not quoted: the ICC texts on this
disk are read under a single-reader licence, ADR 0187).

ICC.1:2022 clause 10.12.1 permits four combinations of a `lutAToBType` tag's five elements — B
curves alone; M curves, matrix, B curves; A curves, CLUT, B curves; all five — and clause 10.13.1
permits the mirror four for `lutBToAType`. `pdf-colour`'s `icc.rs` evaluated two of each. A `mAB `
tag without a CLUT was given a zero two-point grid, so every colour became the connection space's
zero code: black under PCSXYZ, a saturated dark blue under PCSLAB. A `mAB ` tag with M curves or a
matrix was refused, which failed the whole profile, and a `mBA ` tag without a CLUT was refused, so
its profile was not bidirectional. The first was a wrong colour drawn with no report; the second
put a version 4 profile on `/Alternate`, which §8.6.5.5 says a reader "shall not" do for a profile
it can process.

**Decision.** One parser, `parse_v4_table`, reads both types; `Lut` gains the two stages a `mAB `
tag runs after its table (`post_curves`, `post_matrix`); a table with no grid passes each input to
the output of the same index. An element whose offset is zero is the identity, which is the
clauses' own reading of a zero offset (the operation is then not performed), so each permitted
combination is the full pipeline with its absent stages skipped. The matrix is clause 10.12.5's
Equation (17), clipped to 0 to 1, and is one function (`affine`) for both types.

**What is refused**, and why it is not a repair: a tag whose elements cannot be joined — no CLUT
where the input and output counts differ (clauses 10.12.3 and 10.13.5 require the CLUT to be present
then), or a matrix on a side that is not three channels wide. Such a tag states no transform, and
Table 65's `/Alternate` is the producer's own answer for a profile that is not supported. Its
falling there unreported is review 2344's I06 to I08, which need a repair class on ADR 3477's
channel in `pdf-colour` and its validator mapping; they are left in order.

**A choice**: a tag naming a combination outside the permitted four (A curves without a CLUT, M
curves without a matrix) is evaluated by the same rule rather than refused, since what it states
is still arithmetic with one answer and a refusal would put a readable profile on `/Alternate`.

Tests: `icc::stage_tests::a_to_cie_table_of_b_curves_alone_is_its_b_curves`,
`a_to_cie_table_of_m_curves_a_matrix_and_b_curves_runs_all_three`,
`a_to_cie_table_of_all_five_elements_runs_them_in_the_clauses_order`,
`a_from_cie_table_without_a_clut_is_evaluated`, `a_to_cie_table_whose_elements_cannot_join_is_refused`.
