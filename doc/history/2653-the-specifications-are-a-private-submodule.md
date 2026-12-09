# 2653 — The specifications are a private submodule, behind tracked links

2026-12-09, `pdf-viewer-lane6`, on main `64bc8ead4`. The owner, the same day: the documents in
`doc/specifications.zip` move to a private repository added as a submodule; "leaving symlinks into
the sub-repository is fine". The orchestrator made `close2/quorra-pdf-specs` (`209fc4a`) and the
deploy key; this round is the tree's half (ADR 5429).

- **Submodule.** `doc/specs`, HTTPS URL, not shallow, `update = none`: git 2.47 skipped it under
  `actions/checkout`'s own `--init --force --depth=1 --recursive` and fetched it under
  `--checkout doc/specs` (measured on a throwaway repository). Its 32 files equal the main
  checkout's clear copies byte for byte (`cmp`). The zip is removed.
- **Links.** 32 tracked relative links: `doc/<name>.pdf -> specs/<name>.pdf`, and
  `doc/md/<name>.md -> ../specs/md/<name>.md`. **Not** `doc/md -> specs/md` as the brief put it:
  the main checkout's `doc/md/` holds 37 more local-only conversions (ETSI, ICC, ITU-T, RFCs) and
  one link would have hidden them. `.gitignore` is `/doc/*.pdf` and `/doc/md/*`.
- **CI.** The test job's unpack step became: read `SPECS_DEPLOY_KEY` (one sentence when unset),
  name the gitlink's commit, `actions/checkout` of `close2/quorra-pdf-specs` at it with `ssh-key`
  into `doc/specs`, then check two links resolve. The eleven `submodules: true` checkouts skip it.
- **Tools.** `worktree.sh` links `doc/specs` in place of `doc/md`; it and `batch.sh open` link
  each local-only document and conversion one by one and leave the tracked links alone;
  `round.sh` checks `doc/specs` is checked out. `tests/batch.rs` gained
  `open_links_the_local_only_documents_and_leaves_the_tracked_links_as_committed` (fails on
  main's `batch.sh`: `doc/md` became a link, the worktree status non-empty).
- **Words.** Every live mention of the zip in `crates/`, `tools/`, NOTICE §3, `doc/environment.md`,
  HANDOVER, PLAN, the reading habit, `third-party-data.md`, RFC 0016; records unchanged. No ledger row.
- **Trap.** The proof worktree shared this lane's build directory: cargo took its units for this
  tree's, so 41 crates' binaries baked the proof's path and read a deleted tree; `cargo clean -p` of each.

**Left, in order.** (1) The orchestrator, landing: `git submodule update --init --checkout
doc/specs` in the main checkout, and the 32 clear files there swapped for the links (the
`doc/md/` directory stays, with its 37 local-only entries). (2) CI's first run with
`SPECS_DEPLOY_KEY`. (3) `doc/specifications.password` and the `SPEC_ZIP_PASSWORD` secret have no
reader; the owner's to delete. (4) `pdf-model`'s `tests/replacement.rs` still says "is not
unpacked" of a specification (crate not touched here).

**Gates.** Over the nine touched crates: fmt 0 (one rustfmt), clippy `-D warnings --all-targets` 0,
rustdoc 0, `pdf-sandbox`/`pdf-media-worker --bins` 0; nextest 0, 4221/4221 after the clean (before
it, 7 failed: this line unwritten, six clip tests without the media worker). Conformance after `git
add -N` 0, 512/512. Fresh worktree of the change, wired as `worktree.sh` wires a lane: status empty,
32 links resolve, conformance 511/512 (this line) and the specification-opening tests 203/203.
