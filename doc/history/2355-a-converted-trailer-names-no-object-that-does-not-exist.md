# 2355 — A converted file's trailer names no object that does not exist

An audit-fix round in the worktree `pdf-viewer-audit`, over one test that has failed on main since
round 2352 (d7f7d76b9): `pdf-transform --test archive`'s
`an_information_dictionary_stating_nothing_goes_and_states_nothing`, for the source whose trailer
states `/Info 9999 0 R`.

- **The cause.** Round 2352's A04 made the validator read `/Info` through `table::states`, so a
  reference to no object states nothing (ISO 32000-2 §7.3.9, §7.3.10) and ISO 19005-4 section 6.1.3
  has nothing to find. The source therefore conforms, and the converter's identity route copied it
  byte for byte with the dangling key. Before 2352, the row failed, the metadata remedy ran
  (ADR 2358), and the rewrite dropped the key. Reproduced on this branch before the fix.
- **The decision** (ADR 3989). By §7.3.9 the output conforms either way, so the clauses leave the
  choice to us. An archival output carries no reference to nothing, whether or not a remedy ran. The
  rewrite's trailer already states `/Info` only where it names a dictionary
  (`information::stated`). So `archive::copied_whole` sends a conforming source whose trailer has a
  key resolving to null to the rewrite instead of the copy. A signed source is still copied, because
  a rewrite moves every byte its signature covers. The test keeps its assertion.
- **Tests.** The failing test passes. `archive::tests::a_trailer_naming_no_object_is_rewritten_unless_a_signature_covers_it`
  covers the four cases: a named dictionary, no key, a dangling key, and a dangling key beside
  `/Perms`.

Ledger: §7.3.9 stays `implemented`. Its row now names `archive/mod.rs` and both tests.

**Gates.** fmt 0 (after `cargo fmt`) and clippy `-D warnings --all-targets` 0 over `-p pdf-transform
-p pdf-archive -p conformance`; nextest `--lib --bins --tests` of the three 2410 of 2411, the one
failure this record's missing Gates paragraph, 0 on its re-run; rustdoc `-D warnings
--document-private-items` of `pdf-transform` 0; `cargo test -p conformance` 0; `pdf-transform`'s
`archive_corpus` walk under `--profile gates` 0. No public type changed, so the fuzz check is not
owed; the open path is unchanged, so launch is not owed.

Trap: round 2352 changed a `pdf-archive` row and ran the nextest of `pdf-archive` and `pdf-syntax`
only. The converter's tests are where a validator reading changes an output. So a `pdf-archive` row
change owes `pdf-transform --test archive`.
