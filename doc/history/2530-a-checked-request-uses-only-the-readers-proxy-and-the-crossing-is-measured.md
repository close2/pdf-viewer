# 2530 — A checked request uses only the reader's own proxy, and the DCT crossing is measured and cut

2026-12-04, worked in the worktree `pdf-viewer-lane5`, on main at `98c538fe7`. The round built two
owner answers: `doc/questions/A1845` and `doc/questions/A1727`.

- **A1845 (ADR 4501).** `--proxy http://host:port` (`submit::reach::PROXY`, `ReaderWord::Proxy`)
  is the only proxy a form, an Annex O import or a signature-policy fetch goes through. The
  window's `Submitter::through` holds it. With one set, every such request is asked about first,
  and the question names the proxy as the address reached. It is sent with `Reach::Proxied` once
  agreed. A revocation fetch never takes the proxy. With none set, the checked path stays
  `proxy(None)`. `tests/submit_proxy.rs` came first and did not compile against main: there was no
  `proxy`, no `Submitter::through` and no `Unreached::proxy`. Its environment test starts the test
  binary again with all six proxy variables set. It passes on main too, and stays as the guard.
- **A1727, the measurement (ADR 4502).** A probe on a copy of the tree timed each stage. On
  `issue12841_reduced.pdf`'s 80 MB frame, under one clock hold, main pays 7.7 ms for the request,
  56.0 for the copy into the region and 51.4 for the copy out, on a 90.4 ms decode: page faults,
  not bandwidth. Populating a fresh region made the copy in worse (89.1). Keeping one region took
  the copy in to 32.3, the copy out to 36.2 and the whole worker round trip from 199.8 to 171.4.
- **The kept region (ADR 4503).** One `memfd` is kept per connection up to 128 MiB, with no write
  seal. Each request states the bytes it may fill. The parent copies out in parallel through a
  pointer, which makes a racing writer harmless. `region.rs`' write-seal test went with the seal.
- **The A/B (ADR 4504).** It covered the whole turn file, A B, B A, A B, in one hold, with the load
  between 8 and 30. `22060` went 143 to 393 ms (band to 216.3), `issue12841` 91 to 170 (band to
  152.4), and `issue13931` missed too. So `pdf-model` stays on `decode_in_place`. Next is the
  decode written straight into the region, then the pool.
- **Trap.** A worker's standard error that is a file kills it with `SIGXFSZ`, because its
  `RLIMIT_FSIZE` is zero. A probe that prints from the worker pipes its standard error.

**Gates.** Over `inherited-descriptors`, `pdf-sandbox`, `viewer-host`, `confined-transport` and
`viewer-ffi`: fmt 0, clippy `-D warnings --all-targets` 0, the four crates' bins 0, nextest
`--lib --bins --tests` 835 of 835 (nothing in `expected-failures-current.json`), rustdoc of the
three touched crates 0, and `cargo test -p conformance` 0. No public type of `pdf-sandbox` changed,
so `fuzz` was not checked. `tools/state.sh --round 2530 launch` and `turn` were queued behind the
clock lock.
