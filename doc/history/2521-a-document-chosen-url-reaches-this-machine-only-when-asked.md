# 2521 — A document-chosen URL reaches this machine or its network only when asked, and an overlong ToUnicode destination is refused

2026-12-03, worked in the worktree `pdf-viewer-lane5`, on main at `990fef29d`. The round built
two owner answers: `doc/questions/A1755` (review 2501, I02) and `doc/questions/A1720` (review
2492, U02). Failing tests came first: A1720's against the worktree before the code, A1755's
against a temporary detached worktree of main, where all five failed (127.0.0.1, `localhost` and
`[::1]` fetched unasked, a revocation location on the loopback fetched and handed on, and
10.255.255.1 tried until the minute's timeout).

- ADR 4435: `pdf_font::tounicode::MAX_DESTINATION_BYTES` is §9.10.3's 512. A longer
  `beginbfchar` destination, `beginbfrange` array element or sequence destination is refused
  whole and named in `unread` by its length; the code falls to §9.10.2's next method.
- ADR 4436: `viewer_host::submit::reach` classes an address by IANA's special-purpose registries
  (RFC 6890 section 2.2; IPv4-mapped, NAT64 and 6to4 by the IPv4 address they carry).
  `transmit` and `fetch` take a `Reach`, resolve the host, check every address and pin the HTTP
  client to exactly those (`reach::Pinned`), with no proxy. A stopped submission, import or
  signature-policy fetch comes back as `Reply::Ask(Unreached)`; the native window (GTK, Qt, the
  C ABI), the winit window and the confined window put its question up, and `Submitter::resend`
  admits exactly the addresses it named. A revocation fetch is refused by name and never asked.
  Trusted lists keep the unchecked path (`fetch_list`); their URLs are not a document's.
- Q1845 asks whether a checked request may go through a proxy the reader names.
- Tests that served on the loopback now agree to it as a person would; the C ABI's revocation
  `send` test now asserts the refusal, since the fixture's locations are on the loopback.

Ledger: 9.10.3 and 12.7.6.2 stay `implemented`, with the new tests and a sentence each.

**Gates.** fmt 0 and clippy `-D warnings --all-targets` 0 over pdf-font, pdf-model, pdf-transform,
viewer-host, viewer-ui, viewer-ffi, viewer-gtk and viewer-qt; the four workers' `--bins` build 0;
nextest of the eight `--lib --bins --tests` under `xvfb-run -a` 0 (6356 passed; the manifest
expects no failure), and viewer-host's again after the last lint-shaped edits 0 (553 passed);
rustdoc `-D warnings --document-private-items` of pdf-font, viewer-host, viewer-ui and viewer-ffi
0; `cargo test -p conformance --no-fail-fast` 0 after `git add -N`. `fuzz` was not checked: no
fuzz target names viewer-host, and pdf-font only gained a constant.
