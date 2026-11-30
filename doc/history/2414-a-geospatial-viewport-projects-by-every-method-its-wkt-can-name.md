# 2414 — A geospatial viewport projects by every method its WKT can name, south of the equator too

A fix round on main at `8cbb456ab`, in the worktree `pdf-viewer-lane3`, taking review 2391's
group G4 (Y02, Y15) on ISO 32000-2 §12.10.4. Each finding's tests were first run against the
tree with its old refusals in place and seen to fail; ADRs 4091 to 4094 record the decisions.

- **Y02.** Six methods Guidance Note 7-2 v74 prints, and no carried EPSG system states, are built
  in both directions and read by identifier and by name: Mercator (variant C) 1108 and
  Orthographic 9840 on their printed examples, Equidistant Conic 1119 on its example and by ESRI's
  `Equidistant_Conic` (refused where its parallels state no cone, ADR 4093), Pseudo Plate Carrée
  9825 in the system's angular unit, and Vertical Perspective 9838 and its orthographic case 9839
  on their printed values at the example's 73 m (`projection/perspective.rs`, ADR 4092: positions
  on the ellipsoid, the reverse the line of sight's first meeting with it). Before the fix the
  Orthographic, Equidistant Conic and Mercator (variant C) tests failed with
  `UnsupportedMethod`. `epsg/tests.rs`'s `method(9840).is_none()` became an assertion that all
  six are mapped and that 9814 is not; 9814 and 9821 are excluded by name (ADR 4091).
- **Y15.** The oblique stereographic centred south of the equator is the northern one mirrored,
  section 3.6.1.1's sign-reversal sentence read as that reflection (ADR 4094, superseding ADR
  1587's refusal, which gained a pointer line). The finding's test failed with `Unsupported`.

`Method` and `Parameters` are public and grew; no crate outside `pdf-model` names either. Page one
pays nothing: the methods are reached only from a `/Measure` `/GEO` viewport's system.

Ledger: §12.10.4 stays `implemented`, its note naming the six methods and the two exclusions.

**Gates.** fmt 0 and clippy `-D warnings --all-targets` 0 over `-p pdf-model -p conformance`;
`pdf-sandbox --bins` 0; nextest `--lib --bins --tests` 0 (4514 passed) over `pdf-model` and the
reverse dependents that read its geospatial types, `viewer-core`, `viewer-confined` and
`pdf-archive`, whose failures equal `expected-failures-current.json`'s (none); rustdoc
`--document-private-items` of `pdf-model` 0; `fuzz` `cargo check --bins` 0; `cargo test -p
conformance` 0; `tools/state.sh launch` 0, 37 figures banded and 0 outside.
