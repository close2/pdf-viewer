# 2541 — A DCT raster is decoded into the region, and `DCTDecode` stays in place

2026-12-05, worked in the worktree `pdf-viewer-lane3`, on main at `585cc526d`. The round built the
rest of the owner's `doc/questions/A1727`: the decode written into the region, the A/B, and the
pool the A/B still asked for.

- **The decode into the region (ADR 4561).** The worker maps the kept region before it decodes. A
  frame asked for as RGBA directly is written there, in bands (`restart::decode_bands`) or whole
  (`zune-jpeg`'s `decode_into`), and the answer says so (`protocol::encode_written`). The probe,
  ADR 4502's rebuilt on copies of the tree, 15 rounds an arm under one clock hold, took
  `issue12841_reduced.pdf`'s worker round trip from 128.3 to 115.4 ms against 77 in place: the
  32 ms copy in is gone, and so are the faults of the worker's own raster. The parent's copy out
  (24 ms) stays. The region has no write seal, is used again, and `pdf-model` rewrites its samples.
- **The A/B (ADR 4562).** It covered the whole turn file, A B, B A, A B in one hold, with
  `RUSTC_WRAPPER=` empty. The medians were `22060` 138 → 431 ms (band to 216.3), `issue12841`
  95 → 169 (to 152.4) and `issue13931` 72 → 123 (to 125.0). So `pdf-model` stays on
  `decode_in_place`.
- **The pool (ADR 4563).** It used up to four workers, each started on a request that found every
  live one busy. It cost nothing at launch, about 3 MB resident a worker, and up to 128 MiB of kept
  region each. Its A/B ran at a load of 7 to 68, and A itself missed its band in two walks. P's
  `22060` median was 279.5 ms, so it still missed and no band moved. The pool is not kept: its
  only measured purpose missed, and the shared sandbox would have started four workers for JBIG2,
  JPEG 2000 and CCITT with nothing measured to ask for them. ADR 4563
  describes it, for a quieter machine to measure again.
- **Trap.** Copies of the tree made with `git archive` lack the submodules and the ignored
  documents the walk reads (`doc/pdf.js`, `doc/PDF20_AN001-BPC.pdf`). The first A/B ended in
  seconds with every child "measured nothing". Link them in before the hold.

**Gates.** Over `pdf-sandbox`, `pdf-model`, `inherited-descriptors`, `viewer-host`,
`confined-transport` and `viewer-ffi`: fmt 0, clippy `-D warnings --all-targets` 0, the four
crates' bins 0. The Windows lint first failed on `answer_to` and `Delivered`, which only the Linux
worker reads; both are now `cfg`-gated. Rebased with rounds 2544 and 2543 on `f0b1a246f`: the
workspace check and clippy `-D warnings` 0, the Windows lint 0, the worker bins 0, nextest `-j 8`
12700 of 12701 (the one, conformance's outside-path rule on this record, fixed), rustdoc 0, fuzz's
check 0, `state.sh launch` 0 with 49 figures banded and 0 outside, conformance 0.
