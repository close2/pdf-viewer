Status: complete
Given: 2026-12-11, in conversation — transcribed by the round
Owes: land the typed-error change for `Step::path`, `Form::resolve`, `Form::set`, and `Ran::outcome` (review 2315 finding E14, ADR 6565), adapting `crates/viewer-core/tests/document_trigger_timing_residual_audit.rs` with `.map_err(|error| error.to_string())` at the runner calls while keeping every assertion, input, and expected outcome unchanged and listing the file in the round's record

> Q2296: agreed

Reading: Yes (extending A875). A round landing a typed-error change requested by a review finding may adapt an owner audit test's use of the changed error API via `.map_err(|error| error.to_string())` so the test's runner still composes its refusal, leaving all assertions, operands, inputs, and expected outcomes unchanged and recording the edited test file.
