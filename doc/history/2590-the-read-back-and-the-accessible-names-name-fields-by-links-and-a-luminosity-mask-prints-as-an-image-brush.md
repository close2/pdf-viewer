# 2590 — The read-back and the accessible names name fields by links, and a luminosity mask prints as an image brush

2026-12-07, worked in the worktree `pdf-viewer-lane6`, on branch `round-2590` on rounds 2584, 2583
and 2587. Record 2569's left items (review 2496's B01 under the owner's A1744), and ADR 4896's
bounded statement from record 2586.

- Witnesses first, each B01's chain (4096 fields, each `/T` one shared 64 KiB string).
  viewer-core `tests/hostile_read_back.rs`, the read-back's `text_kept` over the chain's printed
  page with one field lost (64 MiB counted): on the base refused a 4 MiB allocation; now 13.6 MB
  in 0.26 s, the lost field named in full. viewer-gtk
  `a_listened_to_chains_controls_describe_themselves_within_a_bound`: 64 described controls raised
  the high-water mark 264 MB; now 8.4 MB, and 4096 in 1.0 s. viewer-qt
  `a_deep_chains_controls_are_spoken_within_a_bound`: control 0's accessible name was 64 KiB; now
  4096 names are 4 MiB in 1.4 ms.
- ADR 4925: `FieldText::name` is a `&dyn Display`, written out for a lost field only, keeping
  `print-job` free of `pdf-model`; `NameOnPaper` loses `Deref` and its `OnceLock`.
- ADR 4926: `FieldName::shown_within` keeps the partial names nearest the field after an
  ellipsis; `viewer_accessibility::control_name` bounds a control's accessible name at 1024 bytes
  (GTK's description, Qt's `Host::control_spoken`); tooltips stay whole.
- ADR 4927: a luminosity mask or a mask with `/TR` is an `ImageBrush` `OpacityMask` of the
  oracle's values (alpha `255 − v` under one black rectangle on the white page), placed by its
  unit square onto the device rectangle and into the list's space; the reader reads it as an
  alpha mask of one image; `Construct::MaskNotAlpha` is retired. `print-job`
  `tests/raster_masks.rs` failed first on the region; now no fallback, within one level, the
  brush read from the markup covering the content, upright and turned. `print-windows`
  `soft-masks.pdf` dry-runs with no region; CI prints it. RFC 0017 §3.5's row restated.
- Left: `Answer::Field`, the edit commands and `Event::ListOpens` across the confined protocol
  and the C ABI, one name each, as text.

**Gates.** Over pdf-model, print-job, print-windows, viewer-core, viewer-host, viewer-gtk, viewer-qt,
viewer-ffi, viewer-confined, viewer-accessibility and viewer-ui: fmt, clippy `-D warnings
--all-targets` (after five arithmetic, doc and midpoint findings in the new code), the Windows lint,
the worker builds, rustdoc private of five crates (two reruns after the disk quota was hit) and fuzz
exit 0; nextest 5601 of 5601, no expected failure; conformance exit 0 after `repair_census` asked
for a `not a repair:` mark on `shown_within`'s cut.
