# 2361 — A phased-out suite never earns an unqualified valid, and a host may choose the real-time rules

A clause round on `doc/questions/A1172` (option 2) and what round 2359 left of A1171, in
`pdf-viewer-gwg`.

- **The constraint (ADR 4011).** `ts_119_312::Issue::withholds`: a component of the signature's own
  suite (Tables 1-4, 6, 7) not listed, or phased out by the best signature time. Annex A's
  introduction is the reading that puts MD5, SHA-1 and a modulus under 1 900 bits there.
  `Verdict::under_suites` withholds as `Reservation::SuiteNotAdmitted`; `notes` asks `Report::of`
  for every `Valid` first, so the assessment is said beside a withheld word and beside a locally
  valid one.
- **The setting.** `TrustPolicy::suites: SuiteConstraint` (a new field, not beside the lists: it
  binds without lists). The three owner `*_spec_audit.rs` literals gained it at its default,
  compile-only. Crosses the confined protocol as one byte.
- **The host words (ADR 4012).** `--accept-phased-out-suites` and `--real-time-revocation` in
  `ReaderWords`/`Trusting`; `Words` and `Stated` setters; `quorra_settings_accept_phased_out_suites`
  and `quorra_settings_real_time_revocation` in the ABI, header, C# and the C program; 399 entries.
- **REQ-4.5-01 i) (ADR 4013).** `revocation::status_within_issued` returns the deciding instance's
  issue instant; `Trust::Anchored`, `Anchored` and `Valid` carry `revocation_issued`;
  `Report::freshness` and a sentence in the EU report.
- **Failing first.** With `under_suites`, the local suite sentence and the target's issuance planted
  out, the new tests failed as listed in the report; restored, they pass.
- **Owner's test.** `pades_report_spec_audit` runs RSA-2048 at a January 2027 clock and expects
  *locally valid*; Table 6 phases that modulus out at the end of 2026, so A1172's default withholds
  it. Not edited beyond the field; `doc/questions/Q1286` asks which gives way.
- **Left.** A time-stamp token's own suite under the constraint; the session ABI's rule set.
- **Trap.** A Python heredoc's `'''…'''` eats a backslash-newline: a Rust string continuation
  written through one lost its `\` and ran the words together; use `r'''` for Rust source.

**Gates.** fmt 0; clippy `-D warnings --all-targets` 0 over pdf-signature, pdf-pki, viewer-core,
viewer-host, viewer-ffi, viewer-confined and conformance; sandbox 0; fuzz `cargo check --bins` 0;
nextest `--lib --bins --tests` of those seven 2673 of 2675 passed, the two failures this record's
Gates paragraph (fixed, re-run 0) and the owner's `pades_report_spec_audit` (Q1286); conformance
101 on this paragraph alone, re-run 0; rustdoc `-D warnings --document-private-items` 0 for
pdf-signature, viewer-core, viewer-host, viewer-ffi and viewer-confined.
