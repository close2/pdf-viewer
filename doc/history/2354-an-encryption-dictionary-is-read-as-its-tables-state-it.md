# 2354 — An encryption dictionary is read as its tables state it, an inconsistent one is named, and an undecryptable stream is never saved empty

An audit-fix round in the worktree `pdf-viewer-audit`, over review 2334's fix group B (P02, P05,
P04) and P03 of group A. Each finding has a file `tests/encryption_fixtures.rs` encrypts by the
clause's own steps, and the seven tests failed on the unfixed source before the fix.

- **2334-P02.** `crypt::key_length` defaults to 16 bytes at `/V` 4 and above: Table 20's 40-bit
  default is the `/Length` row's, "only if V is 2 or 3", and the `/V` 4 row fixes 128 bits. A `/V` 4
  `V2` or `AESV2` file with no `/Length` anywhere now opens under its user password (ADR 3986).
- **2334-P05.** `crypt::version_and_revision` sorts every `/V` and `/R` by Table 21's `/R` row:
  the tabled pairs are read; `/V` 0 and 3, `/V` 2 or 3 at `/R` 2, `/V` 1 or 2 at `/R` 4, `/V` 4 at
  `/R` 3, 5 or 6 are read by the revision's rule and recorded as the new repair class
  `syntax/encryption-version-revision` (mapped in `pdf-archive` to `file-structure/no-encryption`);
  `/R` 5 or 6 under `/V` below 4, `/V` 4 at `/R` 2, `/V` 5 at `/R` 2 to 4, and a `/V` Table 20 does
  not define are refused by name. At `/R` 2 the key is 5 bytes whatever `/Length` says (Algorithm 2
  step (i)). ADR 3985 has the table.
- **2334-P04.** `chain_of` refuses a `/Crypt` stage past the first position as
  `MalformedChain::CryptNotFirst` (§7.4.10), and `stream_filter` reads the crypt filter from the
  first stage only (ADR 3987).
- **2334-P03.** `write::incremental_update` refuses a replacement stream whose decryption failed as
  `UpdateError::UndecryptedStream`, so `pdf-transform`'s `update.rs` comment is now true (ADR 3988).

P01 waits for Q1223 and was not touched; P06 and P07 are viewer-core's. Fuzz seeds for the shapes
are in `fuzz/corpus/crypt/r2354-*` and `fuzz/corpus/document/r2354-crypt-not-first.pdf`.

Ledger: no status changed; §7.4.10, §7.5.6, §7.6.2, §7.6.4.2, §7.6.4.3.2 and §7.6.6 were already
`implemented`.

**Gates.** fmt 0 and clippy `-D warnings --all-targets` 0 over `-p pdf-syntax -p pdf-model -p pdf-archive -p conformance`; `cargo build -p pdf-sandbox --bins` 0; nextest `--lib --bins --tests` of `pdf-syntax`, `pdf-model` and `pdf-archive` 0 (4113 passed, none failed, the manifest empty for them before and after); rustdoc `-D warnings --document-private-items` of `pdf-syntax` and `pdf-archive` 0; `cd fuzz && cargo check --bins` 0; `cargo test -p conformance` 0.

Launch is not owed: an unencrypted file never reaches `Encryption::new`, and the one change on its
path, `chain_of`'s §7.4.10 check, is a scan of the filter names already read.

Left: P01 (Q1223), P06 and P07 (fix group C, viewer-core).
