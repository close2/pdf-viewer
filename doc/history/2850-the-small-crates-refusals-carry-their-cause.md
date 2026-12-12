# 2850 — The small crates' refusals carry their cause

2026-12-12, `pdf-viewer-lane6`, `round-2850` (`main` after 2845, fast-forwarded: the branch was cut
one commit before 2845's merge), the audit lane: review 2038's refusal typing for the eleven crates
no round had taken, and round 2845's left item (6).

- **50 `map_err(|_| ..)` sites** (ADR 7005): `print-windows` 9, `pdf-script-worker` 8,
  `viewer-ffi` 6, `confined-transport` 6, `viewer-host` 6 (one a test's), `pdf-script` 4,
  `windows-sandbox` 3, `windows-projection` 2, `xfa-form` 2, `render-cpu` 2, `raster-scene` 2.
- **Six carry**: both script wires' `WireError::Utf8` and `xfa-form`'s `XmlError::NotUtf8` hold the
  `Utf8Error`; the print capabilities document's refusal names it; a tray offering other than one
  bin says how many.
- **44 kept**, a reason at each site the sentence did not already give: widths and counts,
  conversions after a split of that length, `FromUtf16Error` and `AddrParseError` (nothing to
  carry), parses whose text is carried, `HRESULT`s carried whole, `viewer-ffi`'s C `Status`, the
  glimpse whose caller redraws whole. `render-cpu`'s `groups.rs` width is left uncommented: its
  sentence names the size, and the file is the page walk's stage 6, not re-read here.
- **No silent default.** Two sites state another value than the one given, both unreachable and in
  types outside this lane (`ConversionRefused::Planes`'s `u32::MAX`, `raster-scene`'s
  `UnknownClip` for a clip count past `u32`); each site's comment says so.
- **`WriteError::Inconsistent`**: one cause (the writer meeting what the classification ruled
  out), so one variant; its sentence and documentation now name every case, not only a clip.
- **Windows-only sites no Linux test reaches**: `print-windows`'s `abi/` (four), `windows-sandbox`
  (three), `windows-projection` (two) — read by the Windows lint only.
- **Tests**: a refusal sentence and an XFA packet that are not UTF-8 say where they stop; two
  offered bins are counted.

Ledger: no row moved (error plumbing under reviewed rows). `expected-failures-current.json`
unchanged (empty). No owner audit file edited. Q2351 and ADRs 7006 to 7012 unused. No stage
stamped: no teaching stage rests on a changed file.

**Gates.** `final.sh` over the ten changed crates and their 30 reverse dependencies, with
`audit-diff` and `fuzz`, one run on the final source (stamp `b4bd7b49b7e69b0d`): fmt 0, clippy 0,
bins 0, windows 0, nextest 0 (9843 of 9843), audit-diff 0 (0 failed, 0 expected), doc 0, fuzz 0,
conf 100 on this paragraph's placeholder alone (539 of 540); `-p conformance` on this record: 0 (540 of 540).

**Left, in order.** (1) Q2326, then C07. (2) Q2312, then `quorra-print`'s list. (3) A document
opened after launch is prepared nowhere. (4) Q2302, ADR 6614. (5) `pdf-model`, `pdf-sandbox`,
`pdf-archive-convert` and `raster-gpu`'s `map_err(|_|` sites, when their lanes free them.
