# 2564 — The PDF/UA check reads annotations and namespaces

2026-12-06, worktree `pdf-viewer-lane4` on main at `68b0f1cef`. `doc/todo/81`; record 2557's 78 inputs
veraPDF fails and our check passed, in the order 7.18.x, 8.2.4, 7.2.

- **Part 1 section 7.18 (ADR 4733)**: an annotation is filed under `Annot`, a widget under `Form`, a
  link under `Link` (7.18.1 with ISO 32000-1 14.8.4.4.3, 7.18.4, 7.18.5); an empty `/Alt` describes
  nothing (7.18.1) and a link's `/Contents` is a non-empty string (7.18.5); `TrapNet` is refused
  (7.18.2); a `PrinterMark` stays out of the tree (7.18.8); each media clip data dictionary an
  annotation's actions play states `/CT` and `/Alt` (7.18.6.2). 7.18.1's exemptions cover all of 7.18.
- **Part 2 section 8.2.4 (ADR 4734)**: every element ends in the PDF 1.7, PDF 2.0 or MathML
  namespace, one stating none at a PDF 1.7 type, and no type of an explicit namespace is mapped,
  directly or transitively, to another of the same. `Tree::role_steps` gives the role map's chain.
- Five fixture tests in `pdfua/tests.rs`, each with its passing and failing halves.
- **The 78** (a probe of `pdfua::check` over the samples against record 2557's veraPDF column): 18 leave (7.18.x ×10, 8.2.4 ×8), 60 stay, none newly refused while veraPDF passes.
  Of the 30 this round took, 12 stay by the clause: `7.18.1-t02-fail-c` (a `/Contents` key, empty —
  7.18.1 asks only the key), `7.18.6.2-t02-fail-b` (`/Alt [() ()]`: the key is present),
  `7.18.7-t01-fail-c`/`-d` (empty `/F` or `/UF`: 7.11 asks the keys), `8.2.4-t02-fail-a` (`LI`
  mapped to itself: §14.7.3 NOTE 2 permits circles, and itself is no "other" type), `7.2-t19-fail-a`
  to `-c` (an `L`'s children are a "should" in ISO 32000-1 Table 336, ADR 4642), `7.2-t42`/`-t43` ×4
  (part 2's regular rows read into part 1, ADR 4651). The other 48 are rules not built, or record 2557's readings: 5-x ×6, 7.1 ×7,
  7.10/8.7 ×4, 7.4.4 ×4, 7.5 ×4, 7.9 ×3, 7.20 ×2, 8.2.5.x ×7, 8.8 ×2, and one each of 7.15, 7.16,
  7.3, 7.7, 7.21.3.1, 7.21.4.2, 8.10.1, 8.4.5.3.1, 8.9.2.2.
- Left, in order: part 2's annotation rules (8.9.2.2, 8.9.x); 8.2.4's containment paragraph (ISO/TS
  32005 clause 7, Annex L); part 1 7.1's role-map rules (7.1-t05); 7.4.4, 7.5, 7.9, 7.10/8.7; part 2's
  vertical metrics; media clips reached from `/Renditions` rather than an annotation.

**Gates.** fmt 0; clippy `-D warnings --all-targets` over pdf-model, pdf-archive and pdf-transform 0;
`tools/platform-check.sh --lint x86_64-pc-windows-gnu` 0; the four worker bins 0; nextest `--lib --bins
--tests -j 8` under `xvfb-run -a` 0, 6846 passed, the manifest expecting none; rustdoc 0; `fuzz` 0;
the PDF/UA walk (`pdf_ua_claim`, under `bounded.sh --lock --tree 12`) 0, inputs 526, met by both 239,
(c) 0 for every operation, veraPDF alone failing 60; `state.sh writer`'s other walks were stopped (143) after
`writer_corpus` met the 6 GiB tree ceiling (137) while compiling inside its hold, and are the train's; `cargo test -p conformance` 101 on four of ours (two ISO 32000-1 `§` citations, three
unattributed quotations, one default unmarked, this record's placeholder), then its three tests 0.
