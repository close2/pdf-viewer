# 2422 — A confined host reads only what its worker's build writes

Round 2422, in the worktree `pdf-viewer-lane4`, on main at `c417c89e6`. It closed review 2385's
five open findings, W05 and W08 to W11. ADRs 4123 to 4125.

- **W08** (ADR 4124): `pdf-vfs`'s four decoders end with `Reader::finish` (`WireError::Trailing`);
  the transform broker reads every request through `whole` and `confined::request`, and a payload
  a kind does not take is `Stopped::Malformed` (`EXIT` and `PASS` included); `pdf-sandbox`'s
  raster reply takes an opacity flag of 0 or 1 and colour tags 0 to 4, a profile under 3 alone.
- **W09** (ADR 4124): `viewer-confined`'s `answering::check` reads a `Reply` against its `Query`,
  one arm a question; a mismatch is `ConfinedError::WrongAnswer` and the worker is cancelled.
  `quorra-confined`'s focus query sends a failed query to `died` instead of dropping it.
- **W10** (ADR 4125): the script client charges `charged(reported, handed)`, at least one step a
  run and a count past `handed + 1` refused as garbled; `decode_pcm` bounds the rate by
  `aac::MAX_RATE` and the speaker mask to none or one speaker a channel.
- **W11**: `Host::stream`'s and `Host::died`'s rustdoc moved back to `read_frame` and
  `still_running`.
- **W05** (ADR 4123): every greeting carries a build stamp. `confined-transport/build_stamp.rs`,
  included by five new `build.rs`, hashes the crate's `src` and the transport's into
  `CONFINED_BUILD`; `greeting::Identity` is the magic and the stamp, the greeting is 26 bytes,
  and a worker from other sources is `TransportError::OtherBuild`, which `viewer-confined` maps to
  a failed start. The fingerprint a test pins was weighed and refused: it asks a person to keep
  the discipline the finding shows was not kept.

The `pdf-vfs` test was seen to fail before its fix (the tail accepted, `wire.rs:1097`); the
others were written beside their fixes, each asserting a refusal the old decoder could not make.
No ledger row moved: none of the five touches a clause.

**Gates.** Over `-p confined-transport -p pdf-vfs -p pdf-transform -p pdf-sandbox -p
viewer-confined -p pdf-script-worker -p pdf-media-worker -p viewer-ui -p viewer-host -p
stream-witness -p pdf-fuse -p pdf-vfs-ffi`: `cargo build -p pdf-sandbox --bins` exit 0; nextest
`--lib --bins --tests` 2751 passed, 43 skipped, exit 0, no difference from
`expected-failures-current.json` (empty); fmt exit 0; clippy `-D warnings --all-targets` exit
0; rustdoc `-D warnings --document-private-items` exit 0 for each touched crate;
`cd fuzz && cargo check --bins` exit 0; `cargo test -p conformance` exit 0. Launch not owed:
neither `pdf-model` nor the launch path changed.
