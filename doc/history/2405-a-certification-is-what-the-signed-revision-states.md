# 2405 — A certification is what the signed revision states

Round 2405, in the worktree `pdf-viewer-lane3`, on main at `70841ee89`. It fixed review 2387's Y02
(closing review 2319's G01) and Y06, and review 2388's Y11. Each fix has a test that failed with
the fix reversed and the test kept, and passes with it. ADRs 4058 to 4060.

- **2387 Y02** (ADR 4058): `pdf_signature::signature::certification` reads §12.8.2.2's level from
  the signature dictionary's own `DocMDP` transform, and `viewer_core::notes`'s `Compared::of`
  asks it of the revision the signature signed (`Comparison::signed_revision`), not of the current
  catalog. What a later revision changed — `/Perms` dropped, the level restated, the transform
  removed or stated only later — is said beside the ranking. Tests: `signature_binding.rs`'s
  `an_update_that_drops_perms_does_not_lift_the_certification` and
  `a_looser_level_restated_after_signing_does_not_loosen_it` (red: "locally valid"), with two
  controls, over `pdf-signature`'s `docmdp_dts/base-signed.pdf`.
- **2388 Y11** (ADR 4059): `trust::EndEntityAnchors::Current` accepts an end-entity anchor only
  where it is current; the reader's listed run uses it, `Verdict::reached` no longer waives a
  required status for an empty path, and `level::determine` keeps REQ-4.2-03 d)'s waiver for its
  own run. Tests: `a_listed_signer_past_its_validity_is_not_called_valid` and
  `a_listed_signer_inside_its_validity_is_valid_only_where_the_host_accepts_no_status` (red:
  "valid under the trusted list"), and two unit tests in `verdict/level/tests.rs`.
- **2387 Y06** (ADR 4060): the interpreter's `clone` needs `CLONE_THREAD`; `clone3` is answered
  `ENOSYS` by a filter installed before the allow-list. Test:
  `confinement.rs`'s `a_confined_interpreter_starts_threads_and_no_process` (red: the fork was
  permitted). The first build installed the second filter after the allow-list and killed every
  thread, since `seccomp` itself is not on the list.

Ledger: §12.8.2.2, §12.8.2.2.2 and §12.8.3.4.5 were `implemented` and stay so.

Left: `/UR3` rights are still read from the current `/Perms`, and an update that drops `/UR3`
drops that signature from the report; an end-entity anchor's revocation is not asked through an
issuer the document carries.

**Gates.** Over `-p pdf-signature -p viewer-core -p pdf-sandbox -p viewer-confined -p
pdf-transform -p pdf-vfs` (the touched crates and the dependents the verdict and the interpreter
profile reach): fmt 0; clippy `-D warnings --all-targets` 0; `cargo build -p pdf-sandbox --bins`
0; nextest `--lib --bins --tests` under `xvfb-run -a` 0 (3250 passed, 40 skipped, none failed,
nothing against `expected-failures-current.json`); rustdoc `-D warnings --document-private-items`
for the three touched crates 0; `cd fuzz && cargo check --bins` 0; `cargo test -p conformance` 0.
