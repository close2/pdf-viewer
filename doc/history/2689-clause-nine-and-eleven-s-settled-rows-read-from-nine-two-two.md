# 2689 — The settled rows read again from §9.2.2, and §8.9's code list on round 2681's `image/`

2026-12-10, `pdf-viewer-lane7` on branch `round-2689` (47c9e9326, `main`).

**The order.** `reading_order -- 7 8 9 11` from §9.2.2: ranks 29 to 60, each clause read in the PDF and its
note checked against the code. Ranks 1 to 28 were read by rounds 2682 and 2686 and keep their places.

- **Read and true**: §7.6.4.4.8, §7.6.3, §7.6.3.2, §11.7.5.1.
- **§9.2.2**: the position is not one of Table 102's parameters (it is §9.4's text matrix); `Tf` and `Td` are
  `run/text_ops.rs`'s, not `content.rs`'s. New `text_state.rs` test: the first `Td` places the text and the size
  scales in text space units (EXAMPLE 3); a `Tf` that ignored its size failed it.
- **§7.6.4.4.9**: step (f) says the block and `/P` "shall match", not which wins — taking the block is ADR 2962's
  policy; Table 22 reserves twenty-five bits, not eleven (also `serialize.rs`'s `Access` comment). The three
  Algorithm 8–10 rows name the independent-vector test.
- **§7.3.4.3**: the clause ignores white space, not "every character outside" the digits — a stray byte is this
  reader's reported recovery; the completion quotation was 1.7's wording, now the clause's own.
- **§7.5.3**: "no object stream" — `serialize::ObjectStreams::Generate` packs them where asked.
- **§11.7.4.1**: "states no requirement" — it has one `shall`, the opaque model's; the two tests that reach it named.
- **§11.4.2, §7.6.1, §7.3.7, §7.3.8.1**: quotations not verbatim (a bracketed "[can]", spacing); fixed against
  the PDF. **§8.4.3.1, §8.6.6.1, §8.6.6.5, §8.6.6.6, §11.6.1, §7.2.3, §7.6.1**: code lists named where items live.
- **§9.7.5.4, §8.9.6.4, §8.6.6.5, §7.3.7, §7.3.8.1, §7.3.10, §7.4.5, §7.5.1, §7.5.8.1, §7.6.3.1, §7.2.3, §7.3.4.2,
  §7.6.4.4.7, §9.7.2, §11.7.4**: corpus counts and history ("now", "used to", "was `partial`") gone; file-only
  evidence in §7.3.7 and §7.3.8.1 replaced by named tests; §8.9.6.4's code list is `image/`'s.
- **§11.4.2**: "every backend" narrowed to `render-cpu`, whose code the row names.

No status moved. **§8.9's code list** names `convert.rs` and `combine.rs` beside the files it held (ADRs 5655,
5656). `serialize.rs`'s `ObjectStreams` comment carried history ("until RFC 0002"); gone.

**Gates.** `final.sh` over `pdf-syntax` and `pdf-model`, with `platform-check --lint x86_64-pc-windows-gnu` added
for `pdf-syntax`: clippy 0, bins 0, nextest 0 (3954 run, 3954 passed, 25 skipped; `audit-diff.py`: failed 0,
expected 0), doc 0, platform 0; fmt 1 on the new test's line widths, 0 after `rustfmt`. No fuzz check (no public
type changed). Conformance failed this paragraph alone, and is 0 after it.

**Left, in order.** (1) `reading_order -- 7 8 9 11` from rank 61 (§7.6.4.1, 84fdc967a). (2) §9.7.5.4 e) has no
test that an unrecognised keyword ends a section. (3) `function.rs`'s missing `/N` (round 2686's item 2), lane 6's.
