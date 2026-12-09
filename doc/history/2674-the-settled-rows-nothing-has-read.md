# 2674 — The ledger has no partial row, so the oldest settled rows of clauses 7 to 11 were read, and six notes were wrong

2026-12-09, `pdf-viewer-lane7` on branch `round-2674` (12a883f8d, `main`).

`grep 'status = "partial"\|status = "reported"'` over the ledger prints nothing, and has since
2026-11-30. `doc/todo/01`'s list still named five rows as partial or reported; it now says the
blame order goes on over the settled rows (ADR 0465). Taken by rank from that order, oldest note first:

- **1 §8.11.3, 7 §9.7.1, 9–11 and 13–15 §7.6.4.3, .3.1, .4.1, .4.3–.4.5, 19 §7.9.2.1**: read and
  true; §9.7.1's `code` gains `loading/codes.rs` and `loading.rs`.
- **2–3 §8.9.2, §8.9.4**: §8.9.4's note gave the matrix as `[1/w 0 0 1/h 0 1]` "composed with the y
  flip". The printed standard is `[1⁄w 0 0 -1⁄h 0 1]`, and `doc/md/` lost the minus sign. The note
  also said "both backends" when there are three. A new `render-raster` test pins the default device
  and vello, upright and turned a quarter. A planted y flip in `scene/images.rs` failed it. Five
  `render-raster` comments cited §8.9.5 or §8.9.5.2 (Decode arrays) for the unit square; they now
  cite §8.9.4.
- **4 §9.3.5**: the note said Table 103 names the four operators; it is Tables 106 and 107. Two
  tests now cover "unscaled text space units" and "independently of the writing mode" (an
  `Identity-V` font). Scaling T* by `Th` failed the first.
- **5 §11.7.3**: the note said a spot colour is "always" converted to its alternate. With §10.8.3's
  planes (ADRs 1311, 1329) it keeps its own plane through groups, and only in soft masks, which the
  clause requires, and on ordinary frames does it convert. The note now says so, with nine tests.
- **6 §8.6.6.2**: the underlying space is §8.7.3.3's, not this clause's. **8 §9.7.6.3**: a new unit test
  pins `composite_selection`'s order, notdef mapping then CID 0; swapping the two failed it.
- **12 §7.6.4.4.6**: fixtures open R2–R4 on a distinct owner password, and the counter order cannot
  be tested, RC4 keystreams commute. **16 §7.6.4.4.10**: Algorithm 2.A tests only the owner.
- **17 §7.6.4.4.12**: the note derived "the block wins" from step (f). ADR 2962 calls it a recovery
  policy. ADR 3309's report of an unbound revision 6 block was missing; it is now in.

No status moved. **For a sweep**: about 25 comments outside `render-raster` cite §8.9.5 or §8.9.5.x
for the unit square (`render-cpu`, `pdf-transform`, `pdf-render`, `raster/`, `viewer-*`), §8.9.4 in
both editions. Two of those crates belong to other lanes. The command is
`grep -rn '8\.9\.5' --include=*.rs | grep -i 'unit square\|top row\|first row'`.

**Gates.** `final.sh` over `-p render-raster -p pdf-model -p pdf-font`: fmt 0, clippy 0, bins 0, nextest 0
(4138 passed, 33 skipped; `audit-diff.py`: failed 0, expected 0), rustdoc 0, ledger 0, platform 0; conformance 0 after this paragraph (100 without it).

**Left, in order.** (1) Ranks 20 onwards: §8.4.3, §8.5.2, §8.5.2.2, §8.5.3, §8.7.1, §8.7.4,
§8.7.4.5, §8.7.4.5.1, §7.7.1, §7.7.3. (2) The §8.9.4 citation sweep above. (3) The blame order
committed as a program under `tools/conformance` (`doc/todo/01`'s binding rule).
