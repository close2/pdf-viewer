# 2440 — An anchor's issuer is assessed, the store builds the level's path, a sheet stops by state

Round 2440, in the worktree `pdf-viewer-lane4`, on main at `0967243d3`. It took what round 2431's
record left and one flaky test. Each fix has a test seen to fail with the fix planted out. ADRs 4195
to 4198.

- **The flaky print test** (ADR 4198). `sheet_drawing`'s test asserted a stop answered within
  100 ms and failed under a loaded suite. It now reads state, not a clock: `start` hands back a
  sheet with no answer, and after `stop` the answer is `Drawn::Stopped`, over a page of a hundred
  thousand fills.
- **TS 119 312 clause 9.5 over an end-entity anchor's issuer** (ADR 4195). `applicability::Asked`
  carries `revocation_issuer`; with an empty path the report asks clause 9.5 over the signer and
  that issuer as a path's first authority. Test: `applicability/tests.rs::an_end_entity_anchors_issuer_key_is_asked_by_clause_9_5_in_the_report`.
- **`level::determine` takes the DSS store's certificates** (ADR 4196). Clause 4.3's three
  functions and `level::Asked` take `stored`; `determine` builds its path with
  `Signature::trust_beside`. Test: `level/tests.rs::the_stores_certificates_build_the_path_clause_4_2_validates`,
  over a generated root, authority and signer whose `SignedData` carries the signer alone.
- **A fetch route for revocation** (ADR 4197): decided, not built. The host's port carries it
  without changing the renderer's system calls; the level is `Submissions`'; the ADR gives the
  build's order.

Ledger: §12.8.1, §12.8.3.4.5, §12.8.4.2 and §12.8.4.3 were `implemented` and stay so.

Left: ADR 4197's five steps, in its order.

**Gates.** Over `-p pdf-signature -p viewer-core -p viewer-host -p viewer-confined -p
pdf-transform -p pdf-archive -p viewer-ffi`: fmt exit 0; clippy `-D warnings --all-targets` exit 0;
`cargo build -p pdf-sandbox --bins` exit 0; nextest `--lib --bins --tests` under `xvfb-run -a` exit
100, 32 media tests failing because `pdf-media-worker` was not built in this build directory — all
32 passed after `cargo build -p pdf-media-worker --bins`, so nothing against
`expected-failures-current.json`; rustdoc `-D warnings --document-private-items` of the three
touched crates exit 0; `cd fuzz && cargo check --bins` exit 0; `cargo test -p conformance
--no-fail-fast` exit 0.
