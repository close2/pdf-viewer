# 2576 — A category is held to its closed choice, and a namespace's map reaches the role map

2026-12-07, worked in the worktree `pdf-viewer-lane3`, on main at `24212c55f`. Record 2571's three
items left, in its order, under the owner's "elegant remedy first, else a stated loss"
(`doc/todo/81`); Q2069 stays the owner's.

- ADR 4813: the container row (ISO 19005-2 6.6.2.3.3) holds Table 4's `pdfaProperty:category` to its
  closed choice, the one closed choice the four tables state. A value in other letter case names one
  value and carries it (`ContainerField::restated`); the converter writes it back in the table's
  letters with `pdf_model::xmp::restate_field_values` (either spelling, any depth) under the
  mechanical rewrite renamed `extension-schema-spellings`; any other value makes the description
  incomplete, the container's discard at `metadata-property`.
- ADR 4814: where a namespace's `/RoleMapNS` maps a type to a PDF 1.7 standard type and a PDF 1.7
  reader reaches none, `/RoleMap` gains the entry (`role-map-from-namespaces`), unless an element
  stating no namespace has that `/S`, the map already names it, or namespaces disagree.
- ADR 4815: a type no mapping reaches (`math`, an unmapped `Q` or `Title`) is the new loss
  `unmapped-structure-type` at 2b and 2u, named in `past_iso_32000_1` and in the header's
  `xmpMM:History` line; at 2a the header is refused naming section 6.7.3.4. A type a PDF 1.7 reader
  reads as another standard type stays refused.

**The samples** (`scratch/agent/r2576/convert.tsv`, 9 PDF/UA-2 files at 2b, 2u and 2a with the loss
authorised): the four category files and 8.2.4-t03-a/b convert at all three levels and veraPDF passes
all 18; 8.2.4-t02-fail-c and both 8.2.5.29 files convert at 2b and 2u (veraPDF passes the 6) and are
refused at 2a by name. One `Q` mapped by `/RoleMapNS` to `P` now reaches `/RoleMap`.

**Left, in order.** (1) Q2069's answer. (2) Record 2561's left items. (3) The row
`metadata/extension-property-value-types-are-defined` (6.6.2.3.3's open choices) is still unchecked.

**Gates.** fmt 0; clippy `-D warnings --all-targets` over pdf-model, pdf-archive and pdf-transform
0; `platform-check --lint x86_64-pc-windows-gnu` 0; `pdf-sandbox`, `pdf-media-worker` and
`pdf-transform` bins 0; nextest `--lib --bins --tests -j 8` of those three and pdf-spec, pdf-vfs,
pdf-fuse, viewer-core, viewer-host, viewer-confined, viewer-ffi and pdf-retrieve under `xvfb-run -a`
7207 passed, 0 failed, and the manifest expects none; rustdoc of the three 0; `fuzz` 0; conformance 0
(511 passed) after `git add -N`.
