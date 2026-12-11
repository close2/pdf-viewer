# 2764 — One bound on a path's edges, and the sandbox's clock read when it can refuse

Lane 7, bottom-up from round 2760's handover; two slots, the second from the first's handover. ADRs 6317, 6318.

**The shape, run first.** The corpus witnesses never reach raster's processor flattening: the scene boundary refuses
their transforms in 0.01 s. One step inside it the shape is real on a hand-built page, `huge-64.pdf` (one path, 64
cubics 9e8 units across): `Coverage::Cpu` 18.38 s, 440 MiB; the oracle 0.09 s. **One number**, `MOST_PATH_EDGES`
(2^22, `pdf-render`), is read by `render-cpu`'s aliased converter and handed to raster as `Options::max_path_edges`;
raster's flattening counts as it cuts and refuses past it (`RenderError::PathEdges`; the viewer's `Kept::Frame`).

**Why `huge-64.pdf` still drew, in 14.74 s.** Not on the processor: `lane_diff` runs on the RX 580, where
`compute_assist` defaults on, and the hybrid took the fill to the device (its tile is past the atlas, and the winding
question answers yes past the bound). The test ran on llvmpipe, where the assist is off: one frame refused on one
adapter and drawn on the next (trap 87). The reroute now asks first whether the processor's own flattening stays inside
the bound (the depth cap, else `edges_within`, counting without keeping the path) and leaves a fill past it to be
refused by name; a test with the assist forced on failed first (the frame drew). After: `huge-64.pdf` refused in 0.37 s
(run 1.16 s, 109 MiB); `huge-16.pdf`, inside both prices, drawn by the device in 4.27 s. The device's price (about 2^27
edges a frame, by bytes) and the path's differ: right as memory prices, neither a time price — what ADR 6317 leaves.

**The clock.** `GHOSTSCRIPT-688696-0.pdf` read `/proc/<pid>/stat` three times a request. A wait now reads nothing
before the budget could have been spent, and a request within one tick of the last reading starts from it. Over a
fixed 30 s: requests 9 509 → 27 446, `/proc` openings 28 569 → 2 742, `processor_time` 20.9 % → 0.9 % of samples.
Neither compositing witness finishes in 150 s yet. `DisplayList::add_clip` is linear per clip: not a cause.

**Not reached**, in the handover with its profile: the compositing cause (692627: `blend::composite` self 34.8 %).
**Premises not held**: that `huge-64.pdf` drew on the processor, and the first slot's two guesses (a bound counted
per job; a scene conversion that changed the curves). Its first red used 40 curves, inside the bound; 48 are past it.

**Teaching.** `how-a-page-lands-on-the-screen.md` The whole walk and Stages 1, 2, 4, 5 and
`how-a-glyph-reaches-the-screen.md` The whole walk re-read whole: Stage 4 gained the limit both processor rasterisers
read (one number, not one result); Stage 5's `Cpu` lane no longer says its bytes do not depend on the adapter (the
reroute, which keeps the refusal); the rest held. Stamped.

**Gates.** `final.sh` (the six crates; fuzz; the audit difference; `pdf-model`'s `corpus` and `raster_golden` under
`--profile gates`): clippy 0, bins 0, nextest 0 (1 876 of 1 876), audit difference 0 (failed 0, expected 0), fuzz 0,
corpus 0, raster_golden 0, stamps equal; fmt 1 and rustdoc 101 on the first slot's `encode/parallel.rs` (a signature;
a link to the now test-only `raster::flatten`), fixed and re-run 0; Windows lint 101 on `viewer-ui`'s
`window_stages.rs`, not this round's, fixed on main by 3fb56efed after this base; conformance 100 on this paragraph
unwritten and the six stages, re-read and stamped; conformance alone after this record: 537 of 537. Ledger: §10.7.2
`implemented`, §10.7.4 `departed`, before and after.
