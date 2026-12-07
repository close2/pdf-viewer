# 2586 — The thinnest line, mixed mitres and a non-isolated group print as markup

2026-12-07, `pdf-viewer-lane5`, branch `round-2586` on rounds 2581 and 2584. Review 2584 named five
constructions RFC 0017 §3.5 plans that the XPS writer printed as the oracle's region or the whole
page; the coordinator added the trace run after Windows CI run 47801010719.

- **ADR 4893**, built: the thinnest line is a pen one job pixel thick (the oracle's `device_width`,
  bevelled), the device image under a pen one unit thick where the stretch is unequal. Section
  18.1.4 draws a width of 0 as nothing; 18.6.12's convention may be dropped by a consumer.
- **ADR 4894**, built: mixed mitres on a path of lines are the stroker's bevelled outline and the
  kept mitres' triangles in one path, filled non-zero — the oracle's own long-mitre construction.
- **ADR 4895**, built: a non-isolated `Normal` group is the isolated group's canvas; source-over is
  associative and the oracle's `(1 − w)·page + w·buffer` is the isolated result.
- **ADR 4896**, read: a luminosity mask has no XPS statement (section 13.8 reads alpha only); the
  bounded one, an `ImageBrush` of the oracle's mask values, is proposed.
- **ADR 4897**, read: rewriting colours is not exact at anti-aliased edges whatever the opacity;
  one affine map per channel over the whole page is exact and proposed. The page stays the region.
- **ADR 4898**, built: a shaded line's run is filled black at opacity 1/512, a change under half a
  level of any pixel, since Microsoft Print to PDF drops a run with no `Fill`, text and all.
- Tests, each failed first: `stated_constructions.rs` (five: one pixel of ink per column and row,
  similarity and `4 0 0 1`; the kept mitre's corner inked and the refused one's bisector paper; the
  notch at half ink under alpha ½; §11.4.4's ½·blue + ½·green), `gradients.rs` (the trace's
  opacity read from the markup and bounded). `quorra_print.rs`: the new fixture dry-runs with no
  region. CI prints `stated-constructions.pdf`.
- RFC 0017 §3.5's six rows restated.

**Gates.** Over `print-job print-windows viewer-ffi viewer-confined viewer-host viewer-core`: fmt 0,
clippy `-D warnings --all-targets` 0, the gnu lint 0, worker bins 0, rustdoc private 0, fuzz 0;
nextest 1 796 of 1 797, the new fixture's group then apart (17 of 17 rerun); conformance 0 after this.

## Trap

Two anti-aliased elements are never one union where both touch a pixel: a kite filled beside a
bevelled pen left both corners of its base 9 levels light. A construction that splits one object
into elements must show that no pixel is partly covered by two of them, or be one path.

## Left

ADR 4896's raster mask (reader, placement under rotation); ADR 4897's affine transfer after a
census; dashed and curved mixed mitres; mesh T-junctions (not reached).
