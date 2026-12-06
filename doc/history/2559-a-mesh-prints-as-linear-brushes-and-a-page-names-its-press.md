# 2559 — A mesh prints as linear brushes, and a page names its press

2026-12-06, `pdf-viewer-lane6` on main at `b6329b66d`: records 2531's and 2554's left items.

- **Which shadings a brush states** (ECMA-388 section 13 read for each §8.7.4.5 type):
  function-based (type 1, the list's `Sampled`) stays the oracle's region — no brush states a
  function of two coordinates (ADR 4701). Triangle meshes (types 4, 5): a parametric triangle is
  one `LinearGradientBrush` along the gradient of `t`, exact; a colour triangle is a two-stop brush
  where its colours lie on a line within ADR 4509's quarter level, else cut into four until each
  piece does, bounded by 100 000 elements a mesh and twelve cuts (ADR 4702). Patches (types 6, 7):
  tessellated at the job's pixels by the oracle's own `PatchMesh::tessellate`, then ADR 4702
  (ADR 4703). The triangles sit on a `RenderOptions.EdgeMode="Aliased"` canvas inside a
  `VisualBrush` on the shading's path: section 18.1.4's pixel centres and 18.1.7's abutment
  without gaps are the oracle's `MeshRaster` rule, and the path keeps its anti-aliased edge.
- **Read back (ADR 4704)**: `xps::read` reads an aliased visual as one `ShadingKind::Mesh` —
  solid and two-stop triangles as colour corners, other brushes as parameters under one shared
  ramp — so check 3 compares mesh with mesh under ADR 4448's one level.
- **The `PrintTicket` (ADR 4705)**: a page whose `DeviceCMYK` colours went under its output
  intent's profile carries its own ticket, `/Documents/1/Metadata/Page{n}_PT.xml`, naming that
  part by the Print Schema's page-scoped `PageDeviceColorSpaceProfileURI` under
  `PageDeviceColorSpaceUsage` `MatchToDefault` (section 15.1.7 leaves suitability to the consumer).
  `ColourMark::output_intent` says which profile is the intent's, set by the interpreter and
  carried across the confined protocol; `ReadPage::device_profile` reads it back.
- **Tests**: `print-job`'s `tests/meshes.rs` (four exact, two named regions; a planted offset
  error fails the four), `native_colour` and `ticket` for the ticket; `print-windows`'
  `triangle-mesh` and `patch-mesh` fixtures in both test files and CI's loop.
- **CI**: `ci/round-2559-2`, run 47613425610. Windows printed `iccbased-colour`'s `ContextColor`
  fills white (the first run of 2549's fixture), so the loop stopped before the meshes, which
  now print first; `check` failed on main's `pdf-script-worker` `script_column.rs:234`.
  `ci/round-2559-1` is an empty-tree commit (a wrong index path); the rules refused its deletion.
- **Ledger**: no row moves (§8.7.4.5.2 to .8 and §14.11.5 are the renderer's; ECMA-388 has none).

**Gates.** Over `pdf-render pdf-model viewer-confined print-job print-windows viewer-core
viewer-ffi`: fmt, clippy `-D warnings --all-targets`, the gnu lint, msvc clippy, worker bins 0;
nextest `-j 8` 4 810 passed (manifest: none); rustdoc private 0; `fuzz` 0; conformance 0.

**Left**, in order: why Windows prints a `ContextColor` fill white; CI's answer on the meshes; a
colour triangle far from a line (strong Gouraud) is still a region, and the cheaper construction
(stopping a cut where a piece covers one job pixel centre) is unpriced; type 1 stays a region.
