Status: complete
Given: 2026-11-29, in conversation — transcribed by the round
Owes: update crates/viewer-core/tests/pades_report_spec_audit.rs to set suites: SuiteConstraint::PhasedOutAccepted beside UnknownRevocationAccepted while keeping its 2027 clock and existing assertions unchanged (option 1)

> Q1286: as 2027 is very soon option 1 seems like the better option.

Reading:
Option 1. Update `crates/viewer-core/tests/pades_report_spec_audit.rs` to state `suites: SuiteConstraint::PhasedOutAccepted` beside its existing `Acceptance::UnknownRevocationAccepted`, keeping the 2027 clock and keeping the test's subject (certificate binding, signature verification, and document integrity) unchanged.
