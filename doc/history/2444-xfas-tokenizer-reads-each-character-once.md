# 2444 — XFA's tokenizer reads each character once

A measure round on main at `42794466a`, in the worktree `pdf-viewer-lane5`. ADR 4211 is its record of the
profile and the cuts; ADR 4099 and `doc/todo/78` gained a pointer line. ADRs 4212 to 4214 and Q1588 unused.

- **Profile.** `xfa::merged` under callgrind and DHAT, through `xfa_merge_cost --only merge`, on ADR 4099's
  four forms. On `xfa_dhl_shipment` `xmlparser`'s tokenizer was 113 of 262 million instructions, 78 of them
  its own per-character loop over character data and attribute values; names 18, the reference pass 12, the
  names' SipHash 11. The tokenizer allocates nothing.
- **Cuts**, in `pdf-model`'s `xfa::xml` only: the root element read by a table-driven tokenizer of the module's
  own (`xfa/xml/tokens.rs`), the prolog left to `xmlparser`, no reference pass over a text without `&`
  (−10 to −15 %); the scan as `position` and a name read once (−9 to −12 % more); 64 recent names before the
  hash table (−1 to −4 %); an ASCII name start not decoded (−1 to −2 %). Eight bytes at a time was tried,
  lost on the indented scripts, and taken out.
- **Flate** is the shared filter's: each packet decoded once, `zlib-rs`'s inner loop and its Huffman tables
  (one a deflate block, 1 344 on dhl). Nothing changed in `pdf-syntax`.
- **After**, nine processes each, interleaved, pages dropped, load 2: instructions −25, −29, −24, −23 %
  (dhl 262.4 → 197.4); read, open and merge 60.1 → 50.6 ms on dhl; memory unchanged (DHAT's peak identical).
- **Tests**: `the_tokens_are_xmlparsers` (342 packets) and `every_damaged_packet_reads_as_xmlparser_reads_it`
  (over five thousand one-byte damages) hold the tokenizer to `xmlparser`'s acceptance and tokens; the
  module's merge tests and the example's output on the four forms unchanged.

No public type changed. The read stays off the launch path (ADR 4120).

Ledger: no row moved. Nothing the read keeps or returns changed, so no clause was touched.

**Gates.** fmt 0 and clippy `-D warnings --all-targets` 0 over `pdf-model` and its XFA readers `pdf-formcalc`,
`pdf-script`, `pdf-script-worker`, `pdf-transform`, `viewer-core` and `viewer-host`; `pdf-sandbox`,
`pdf-media-worker` and `quorra-sound --bins` 0; nextest `--lib --bins --tests` of those seven 0, 6303 passed,
none failed, and `expected-failures-current.json` is empty for them; rustdoc `--document-private-items` of
`pdf-model` 0; `cargo test -p conformance` 0 after the three defaults the repair census found were marked;
the counted launch (`tools/state.sh --round 2444 launch`) 0, 37 figures banded, 0 outside. No fuzz check: no
public type changed.
