# 4123 — A confined greeting carries the build of its protocol

Session 2422. Status: **accepted**. Context: review 2385 finding W05; ADR 0458 (`pdf-sandbox`'s
build stamp); ADR 0846 (two workers, one wire).

Four of the five protocols over `confined-transport` changed their wire while their magic stayed:
`PDFVFS01` gained query kinds and operation codes, `PDFMDW01` gained thirteen frames and widened
three replies, `QTRANSF1` gained `SINKS_COMMIT`. Every host finds its worker beside the
executable or in a cargo profile directory, so an older worker beside a newer host is found, and
where a field widened its reply can decode as the wrong shape rather than fail.

Two constructions were weighed.

- **A layout fingerprint a test pins**: a conformance test hashes each protocol's wire files and
  fails when the hash moves while the magic does not. It asks a person to decide, at every edit,
  whether the edit changed the wire, and to move the magic when it did; that is the discipline
  the finding shows was not kept, now with a test to argue with. It also only catches what
  reaches the pinned files.
- **A build stamp per protocol** (chosen): each protocol crate's build script hashes every `.rs`
  file of its own `src` and of `confined-transport`'s `src` into `CONFINED_BUILD`, and
  `greeting::Identity::new(MAGIC, env!("CONFINED_BUILD"))` is what both ends greet and are
  greeted with. The greeting is 26 bytes: magic, stamp, then the three facts of confinement.
  A worker whose stamp differs is ended before anything is asked of it and is
  `TransportError::OtherBuild { ours, theirs }`, named, where a worker whose magic differs stays
  what it was. Nobody has to remember anything.

The hash is one file, `crates/confined-transport/build_stamp.rs`, included by each crate's
`build.rs` with `#[path]`: a build script cannot depend on the crate it builds, and a
build-dependency on `confined-transport` would compile it and `pdf-sandbox` a second time for the
host. What it costs: a comment edited in a protocol crate changes its stamp, so the worker beside
a host is rebuilt with it, which `cargo build` does anyway. What it does not cover, as ADR 0458
says of its own: the compiler and the profile, and the crates whose types a protocol carries,
whose changes reach the wire through an edit to its encoders. It is an accident detector, not a
security control: a subverted worker can send any stamp.

The magic keeps its job of naming the protocol, so a worker of another protocol is still refused
at its first eight bytes; a protocol's owner moves it for an incompatible change as before, and
the conformance check that documents name the magic the code sends is unchanged. The stream
witness under `tools/` has no build script and greets with a fixed stamp, its two ends being one
program and its tests.
