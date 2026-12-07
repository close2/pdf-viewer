# 2581 — A font nothing shows loses its Encoding, and a mark-less annotation's cost is named

2026-12-07, worktree `pdf-viewer-lane3` on main at `a1a64c4d1`. `doc/todo/81`: the archive's
remaining refusal classes, each an elegant remedy or a stated loss.

- **The classes** (record 2577's walk at 2a, 42): flags 12, symbolic TrueType 9, subtype 7, header
  3, catalog language 3, `/N` only 2, JavaScript 2, and one each of the rest. Over all 526 samples
  at 2b, 112 refused: flags 40, symbolic 19, embedded file 18. Every class but the first two was
  already a stated loss the walk does not authorise.
- **Symbolic TrueType (ADR 4854)**: a font no operator shows (a form's `/DR` `SegoeUI`, unembedded,
  `/WinAnsiEncoding`) loses its `/Encoding` without a program to compare; not at 2a/2u where that
  encoding is its `/ToUnicode` exemption (the first build's outputs failed it there, 33 caught by
  the output check). At 2b the PDF/UA claim goes, named.
- **Flags (ADR 4853)**: built as a classification, held as a decision. Where every annotation
  stating no `/F` is a `Link` with no `/AP` whose border Table 166/168 makes width 0, or whose `/C`
  is empty, `Decided::in_this_file` says beside the loss that nothing is marked; the loss is still
  asked for, as A448 says. The first build made the case `Mechanical`; the orchestrator held it, as
  narrowing A448 before the owner replies. Q2079 asks; the build is one arm.
- **What stays (ADR 4855)**: flags (A448), `/FREETEXT` and `Screen` subtypes, the PDF 2.0 headers at
  2a (Q2069 not decided), `p`/`p-pt` languages, distinct `/D` streams, a hidden `Highlight`, a TeX
  attachment, JavaScript and `/AA`, the PUA ActualText, the JPX ranking, two packets, and symbolic
  at 2a/2u. The embedded PDFs elsewhere convert losslessly; carrying that is a derive (A55).
- Fixtures: `tests/archive.rs` (three mark-less links named, still asked; one that draws, unnamed),
  `truetype_cmap.rs` (2b converts, 2u stays refused); each failed first with its branch disabled;
  veraPDF passes their outputs.

**Numbers, the symbolic remedy alone.** All 526 samples (corpus probe, before → after): 2b 112 →
97, 4 124 → 110, 2a 165 and 2u 119 unchanged, none newly refused; veraPDF passes every newly
converted output. The walk (run once with the first build: 2a 33, 2b 21, 2u 29, 4 26) is not run
again; with the flags arm removed its flags inputs return, so derived from its per-class counts:
2a 42, 2b 38 → 30, 2u 38, 4 44 → 36, 2b's (b) 47 → 55, (c) 0.

**Left, in order.** (1) Q2079. (2) At 2a/2u, `fonts/to-unicode-present` raised by the removal for
a font nothing shows. (3) A built-in derive of an embedded PDF, if the owner asks (A55). (4) The 35
veraPDF-only inputs of record 2577.

**Gates.** fmt 0; clippy `-D warnings --all-targets -p pdf-transform` 0; nextest `--lib --bins
--tests -j 8` of pdf-transform and pdf-archive under `xvfb-run -a` 0, the manifest expecting none;
conformance 0 after `git add -N`. Before the hold, also `platform-check --lint` 0, the three bins
0, nextest with pdf-vfs, viewer-host, viewer-ffi 0 (2881), rustdoc 0, the walk 0.
