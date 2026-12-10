# 2724 — The page walk re-read and stamped, and eight notes' figures handed to their commands

2026-12-10, `pdf-viewer-lane7`, branch `round-2724` (`9d019cb38`, `main` after round 2720). ADR 5997.

- **G3-page (ADR 5997).** `how-a-page-lands-on-the-screen.md` was re-read stage by stage against the
  files today's code holds, and it is the first walk stamped (`UNSTAMPED` holds five). The false
  sentences, corrected by stage: **1**, decryption runs at load (`decrypt_object`), not in
  `decoded_stream_data` (W22); the image codecs are not `filter.rs`'s, which stops at them, but the
  image pipeline's, and `pdf-sandbox` confines JBIG2, JPX and CCITT while JPEG runs in process (W09).
  **2**, a recovered page tree's `Pages::get` branch (W27). **3**, the mark goes through
  `draw_painted_mark`, `draw_mark` and `draw`; text in the stroking modes and in Type 3 fonts takes
  other roads; `interpret`'s variants named by what they take. **4**, `Command` has five variants and
  `Shaped` is one of them, while shadings, clips and masks are not commands (W23); `TargetSpec` is
  width, height and transform (W24); the transfer channel is in `transfer_channel.rs`. **5**, the
  rectangle routes are for axis-aligned rectangles, not grid-aligned ones; coverage has three lanes,
  and on a hardware adapter the window takes `Compute`, not the processor (W11). **6**, the group's
  fields (W25); ADR 0047 keeps the shaders' blend functions apart rather than "written again";
  overprint is mostly Normal and otherwise `BlendMode::Overprint`. **7**, the GTK and Qt windows
  draw on the device and read back, and the processor draws only with `--processor` (W10);
  `RenderRequest`'s fields; `interpret_to_draw` replaces where it can; `Uncarried` is in
  `protocol/error.rs`; the frame is presented as `viewer-device`'s layers, with the stand-in in
  `stale.rs` (W26); `Damage` is sent only for a raster or a listed page. Every note now names the
  files its sentences rest on, with directories given as full paths so that they are hashed. The
  quotations are verbatim, and *Run it* holds.
- **Eight notes' figures.** §8.9.7, §9.4.2, §9.6.2.1, §9.7.4.2, §9.7.5.2, §9.9, §11.4.7 and
  §11.6.5.2: each corpus count and each other renderer's figure is replaced by the census that
  prints it and the ADR that recorded it (0270, 0399, 0454, 0459, 0467, 0548, 0765, 0836, 0913,
  0940, 1254, 2532, and the oracle constants' docs), per ADR 5861. Past-tense incidents are now
  present reasons. §9.7.5.2's `collection_gap` carries `to_unicode_gap`'s fifth fact. Round 2716's
  two false 9.7.4.2 claims were already corrected on main.
- **§7.9.4's `code`.** `merge.rs` and `prepare.rs` parse no date and are removed. The files that
  parse one are added: `prepare/metadata.rs`, `attach.rs`, `collection.rs`, `script_annotations.rs`,
  `script_model.rs`, and `viewer-host`'s `panel.rs` and `popup.rs`. The note's count of
  `spec-errata`'s passages is now the command. No ledger status moved.

**Gates.** One `final.sh` over `conformance` (stamps equal): fmt 0, clippy 0, bins 0, doc 0;
nextest 100 (530/531) and conf 100 for one test, `records::every_record_since_the_rule_states_its_gates`,
which is this record before this paragraph (audit difference 1 against 0, this record's own form,
fixed); `records` and `teaching` re-run on the final source pass 10/10, the walk stamped.
