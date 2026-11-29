# Q1286: Does the PAdES audit fixture's 2048-bit signature stay locally valid at its 2027 clock?

Asked by round 2361 (ADR 4011). This blocks nothing, but one test fails until it is answered.

## The situation

A1172 chose option 2: a suite ETSI TS 119 312 no longer admits at the best signature time is not
called valid unless the host relaxes it. TS 119 312 Table 6 lists an RSA modulus of at least 1 900
and below 3 000 bits as `L[2026]`, so a 2048-bit signature is phased out from 1 January 2027.

`crates/viewer-core/tests/pades_report_spec_audit.rs` (an owner audit test) supplies its anchor
with the clock `1_800_000_000` (15 January 2027), no timestamp in the file, and expects
"signature is locally valid". Under A1172's default the report now says the signature is not
called valid because Table 6 phased its modulus out. The round did not edit the test: it gained
the new `TrustPolicy::suites` field at its default, compile-only.

## The options

1. **The test states the relaxation**, `suites: SuiteConstraint::PhasedOutAccepted`, as it
   already states `UnknownRevocationAccepted`. Its subject (binding, signature, integrity) is
   unchanged. This is the round's recommendation.
2. **The test's clock moves** before 2027, inside the certificate's validity (from
   16 November 2026), e.g. `1_796_083_200`.
3. **The assertion changes** to expect the withheld word and the Table 6 reason.
