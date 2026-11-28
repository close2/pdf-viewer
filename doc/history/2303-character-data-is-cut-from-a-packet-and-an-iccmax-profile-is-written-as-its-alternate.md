# 2303 — Character data is cut from a packet, and an iccMAX profile is written as its alternate

Lane `gwg`. This round took two of the three zero-document sites `doc/todo/72` names after round
2301, from planted witnesses. ADRs 3913 and 3914.

- **`metadata/xmp-character-data-only-in-simple-values`** (ISO 19005-2 6.6.2.1, ISO 19005-4
  6.7.2.1, ISO 16684-1 7.2). The witness is an identification packet with text directly in its
  description and a `CDATA` section beside a bag's item. veraPDF 1.30.3 failed it at 6.6.2.1 t4/t5
  and 6.6.4 t1 (2b), and at 6.7.2.1 t4/t5 and 6.7.3 t1 (4). ADR 3913: `xmp::remove_stray_character_data`
  cuts the tokens the reader's own reading names, in the header cut's pass, and the packet is read
  back. The answer is `Stated`, and no loss is asked for. Both targets convert with no profile, and
  veraPDF calls both outputs PASS.
- **`graphics/icc-profiles-claim-a-permitted-edition`** (ISO 19005-2 6.2.4.2). The witnesses are
  the shipped sRGB profile with version 5, and the same with its connection space zeroed. veraPDF
  failed both at 6.2.4.2 t1. ADR 3914: a profile this reader does not draw through is written as its
  Table 65 alternate, ADR 1990's statement, prepared once over every failed part 2 reading. That
  witness converts and veraPDF calls the output PASS. A profile it draws through is refused by a
  new sentence. ADR 2021's header restatement, applied to `ICCBased` profiles, is the next step.
- **`graphics/page-output-intents-have-the-same-shape`** (ISO 19005-4 6.2.3) is not built. Its
  `NotBuiltYet` sentence stands.
- **The census after** (`archive_unbuilt` over `doc/pdf.js/test/pdfs` and `doc/corpora`): 13 sites
  unbuilt at 2b and 7 at part 4, where 2301 left 15 and 8. Every site is `the-fence` or
  `not-this-target`, except `page-output-intents-have-the-same-shape` at 4, 4f and 4e, which is
  `not-built-yet` and reached by no document.

**Gates.** All over `-p pdf-archive -p pdf-transform -p pdf-model -p conformance`: fmt 0, clippy
`-D warnings --all-targets` 0, `cargo build -p pdf-sandbox --bins` 0, rustdoc `-D warnings
--document-private-items` of `pdf-transform` and `pdf-model` 0, `cd fuzz && cargo check --bins` 0.
nextest `--lib --bins --tests` 5513 of 5513 on the final source, and `cargo test -p conformance
--no-fail-fast` 0.
- **Launch.** The first run read `PDF20_AN001-BPC.pdf`'s `peak_anon_mib` at 6.531, outside 4.0 .. 6.5;
  earlier rounds read 6.656 and 7.562 on the same band. The span recording the cut needs was then
  made opt-in, so `Xmp::parse` on the launch path allocates nothing for it. The second run exits 0:
  six documents, 36 figures banded, none outside.
