# 2694 — The settled rows read again from §8.6.4, and a mesh `sh` inside a tiling cell

2026-12-10, `pdf-viewer-lane7` on branch `round-2694` (53f5f54bd, `main`).

**The order.** `reading_order -- 7 8 9 11` from §8.6.4 (rank 41 on this base) to §8.11.4.4 (rank 74), commit
6b589f55a's 34 rows: quotations checked against the PDF flattened to one line, named items against the tree.

- **§8.6.4, §8.6.4.3**: "the identity" and "the whole of the conversion" hold only where nothing stands in —
  `device_family` ranks a `/Default` space, an intent of as many components, and a CMYK intent's black for grey.
- **§8.6.4.4**: §10.3.2 "should establish", not "requires"; `DestOutputProfile` is `output_intent.rs`'s;
  `device_family` ranks `/DefaultCMYK`, §11.7.2's group and the intent — an `ICCBased` space is not among them.
- **§8.6.5.8** (read against `icc::A2b`): a missing intent table falls back by ICC.1:2022 clause 8.10.2 —
  `Saturation` to `A2B0` before `A2B1` (ADR 3975) — not "to the colorimetric one" as "this clause's own
  instruction"; §10.3.1 quoted in its printed form, which Issue #181 retires; ADR 0456 cited for nothing it says.
- **§8.6.5.2**: `X_W` in a quotation; "Component" capitalised inside one. **§8.8**: "the effect" likewise.
  **§8.9.3**: "1 , 2 , 4 , 8 ,". **§8.11.4.4**: NOTE 3 says "are permitted to specify", not "may specify".
- **§8.7.3.3**: "In the underlying space" in quotation marks is not the standard's; the fallback is `tiling.rs`'s.
- **§8.9.5.4**: redaction drops `/Alternates` with the old encoding (ADR 1248); it refuses nothing.
- **§8.6.4.3, §8.6.4.4, §8.6.5.2, §8.6.5.8, §8.7.3, §8.7.3.2, §8.7.3.3, §8.7.4.2, §8.7.4.5.2, §8.7.4.5.4,
  §8.7.4.5.6, §8.9.3, §8.9.5, §8.9.5.2, §8.9.5.4, §8.9.6, §8.9.6.3, §8.10, §8.10.3, §8.10.4, §8.10.4.3, §8.11,
  §8.11.1, §8.11.4, §8.11.4.1, §8.11.4.4**: corpus counts, other renderers' rasters, plant tallies gone.
- **Code lists** named where items live in 20 of the rows. Read and true: §8.9.1, §8.9.6.1, §8.11.2, §8.11.4.2.
- **Comments**: `device_cmyk.rs`, `content/colour.rs`'s `Intent` and `content/image.rs` told their own history;
  `mesh.rs` called `/VerticesPerRow` Table 83's (it is Table 82's).
- **§8.7.4.2**: new `tiling.rs` test, a mesh `sh` in a cell marks every site; with `shading_surface` given the
  page rectangle in place of `painting_bounds`, the first site's probe found nothing and it failed.

No status moved.

**Gates.** `final.sh` over `pdf-colour` and `pdf-model`, with `platform-check --lint x86_64-pc-windows-gnu` added
(both crates are on its list): fmt 1 (the new test's last assertion, one line rustfmt splits), clippy 0, bins 0,
nextest 0 (3676 run, 3676 passed; `audit-diff.py`: failed 0, expected 0), doc 0, windows 0. After rustfmt: fmt 0,
clippy of `pdf-model` 0, the new test passed. Conformance failed this paragraph alone, and is 0 after it.

**Left, in order.** (1) `reading_order -- 7 8 9 11` from rank 75 (§7.4, 9e99e0efc). (2) The later rows of this
range (§8.9 on) were read for quotations, named items and corpus claims more than clause by clause against code.
