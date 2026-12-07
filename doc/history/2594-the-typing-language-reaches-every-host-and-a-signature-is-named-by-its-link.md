# 2594 — The typing language reaches every host, and a signature is named by its link

2026-12-07, `pdf-viewer-lane5` on rounds 2587, 2590, 2585, 2586, 2589, 2591 and 2592 (unmerged).

- **The route (ADR 4957)**: `pdf_model::view::LanguageTag` (held to §14.9.2.2's shape when made);
  `Command::TypingLanguage` on `Command::Author`'s rule; wire kind 66 (a wrong shape is
  `Unbuildable`); `quorra_typing_language` (`QUORRA_OUT_OF_RANGE` for a wrong shape; counts 452 and
  430, the ABI version unmoved, C# declared); `viewer_host::typing`: `--typing-language <tag>`, or
  POSIX `LC_CTYPE` read at the first save, sent before each `Command::Save` by the GTK, Qt and C
  ABI windows and `quorra`. Launch sends nothing. Tests per layer: viewer-core `typing_language`
  (2), viewer-confined round trip and refusal, viewer-ffi `typing_language` (2), viewer-host
  `typing` (2) and the reader word. Q2092 asks whether the platform default stays.
- **Fields and retyped notes (ADR 4958)**: in a document claiming ISO 14289, a typed field value's
  and a retyped free text's appearance is wrapped in `/Span <</Lang (tag)>> BDC … EMC`; a retyped
  producer's note states `/Lang` on its element where the element holds it alone. Three
  `pdfua::tests`, each failing with the decision disabled.
- **veraPDF UA-1** (`r2594/vera/`): Invoice, AcademicAbstract and Form with a note typed through
  `Command::TypingLanguage(de-AT)` fail 5-1 and 7.21.4.1-1 only, as in record 2592; Form with a
  field typed fails 7.21.4.1-1 only, and no 7.2 rule anywhere.
- **Found, not fixed**: a field value typed into Form keeps the PDF/UA claim while its appearance
  draws in the producer's `/DA` font, unembedded Helvetica — veraPDF's 7.21.4.1-1. The save checks
  the appearance font of added annotations only (`appearance_names_an_unembedded_font`).
- **Signature names (ADR 4959)**: `archive::SignatureAt`, a field held as its `QualifiedName`;
  one walk's `Names` builds each once and decodes a shared `/T` once; a refusal names eight and
  counts the rest. Witness: record 2569's chain of 4096 signed widgets, one shared 64 KiB `/T`:
  every name shares one decoded string, the test process peaks under 64 MiB in 73 ms; as text the
  names were up to 32 copies each, about 8 GiB (computed, not run).

**Left, in order.** (1) The field `/DA` font finding above. (2) A preferences-dialogue field for
the typing language, and Windows' keyboard input language for its windows. (3) Record 2589's left
3 and 4.

**Gates.** Over pdf-model, pdf-transform, viewer-core, viewer-host, viewer-gtk, viewer-qt,
viewer-ffi, viewer-confined and viewer-ui: fmt 0; clippy `-D warnings --all-targets` (with
pdf-vfs, print-windows, viewer-accessibility, viewer-device) 0; `platform-check --lint
x86_64-pc-windows-gnu` 0; the three bins 0; nextest `--lib --bins --tests -j 8` under `xvfb-run
-a` of those and the reverse dependents with print-job 7495 of 7496, the one
`typing_into_a_deep_chains_field_holds_its_name_once` past its 2 s processor bound at load 230 and
passing alone in 1.07 s, the manifest expecting none; rustdoc private of six crates 0; fuzz
`cargo check --bins` 0; conformance 0 after `git add -N`.
