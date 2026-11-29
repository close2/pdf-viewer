# 2380 — The archive converter's font remedies audited

A read-only audit of main at `0554e750a`. It built nothing and ran no gate. I worked in the worktree
`pdf-viewer-audit6`.

The question is what a converted file draws and extracts once each font remedy in
`pdf-transform`'s `archive/fonts` has run. The remedies are: a face embedded for an unembedded
font, the program's advances restated, a subset cut, the TrueType `cmap` restated, `.notdef` given
a glyph, and the page photographed. The evidence is the code, read against ISO 19005-2 §6.2.11,
ISO 19005-4 §6.2.10 (`doc/pdfa/`) and ISO 32000-2 §9.6–9.10. Each finding names the failing test a
fix round writes first.

The findings are in `doc/reviews/2380-archive-font-remedies-audit/findings.json`, ids `2380-V01` to
`2380-V05`: **5 findings: 1 high, 3 medium and 1 low.**

## The findings

| id | severity | one line |
|---|---|---|
| V01 | high | The pack, CJK-pack and re-keyed subsets are cut from `SelectedFont::shown` and never ask `shown_complete`. Past the survey's one 4 MiB budget, later codes lose their glyphs, and the validator abstains on exactly those fonts. |
| V02 | medium | The TrueType `cmap` restatement makes a font symbolic and drops `/Encoding` but writes no `/ToUnicode`. Under a format 3 `post`, this tree's own extractor turns 'A' into U+F041. The history says only "no mark moved". |
| V03 | medium | The `/ToUnicode` population is the source's findings. That restatement, and the described route's `RestatedAsType1`, move a font out of a §6.2.11.7.2 exemption it held, so at U/A no map is written. |
| V04 | medium | Constructed field appearances are prepared after the embedding, in `/DR` fonts the embedding cut or restated from the pages' codes alone, so the subset, the restated widths and the derived map miss the field's characters. |
| V05 | low | A shipped or named face that Table 124 admits under the file's own subtype is proved only for advances. Every other route reads the written font back and compares glyph selection. |

**Glyphs that change on a page today.** V01. A long document with a font only the LGC or CJK pack
covers, met after the budget is spent, is converted with characters missing on its later pages,
and nothing reports it. The rest of the archive (`sites.rs`, `to_unicode.rs`, `type3_glyphs.rs`,
`no_descendant.rs`, `truetype_cmap.rs`) refuses or abstains on an incomplete set. These routes do
not.

**Text that extracts differently, silently.** V02 at every level. At U/A it goes with V03, where
the best case is a refusal that `made_symbolic.rs` shows to be unnecessary: that route writes the
map its sibling omits.

## The brief's list, item by item

- **An embedded substitute's metrics against `/Widths`.** Held. Nothing writes `/Widths` where the
  file states one, and where it states none, `state_laid_out_widths` writes the advances the
  window lays out by. Every route proves the program's advances against those numbers with
  `proves`. The described route proves all 256 advances and outlines by read-back. The fitting the
  window drew with is named as the loss `substitute-stretch`, or written into the outlines. The
  remaining gap is that one route proves glyph identity by nothing (V05).
- **Subset completeness.** The survey walks forms, tiling patterns, soft-mask groups, Type 3 glyph
  procedures, `ExtGState /Font`, and every `/AP` state of every annotation. Not covered: the
  budget (V01) and appearances this program constructs (V04).
- **`/CharSet` and `/CIDSet`.** Held. `Embedding::write_into` removes both whenever a program is
  embedded. The `.notdef` routes rewrite `/CharSet` (`cff_notdef_glyph.rs`) and `/CIDSet`
  (`cid_notdef_glyph.rs`, `cid_cff_notdef_glyph.rs`). `pack_face_subset` takes both out of the held
  descriptor. Part 4 states neither requirement.
- **`.notdef` (§6.2.11.8).** Held. A code a face lacks is refused, or is given an empty glyph or a
  copy of glyph 0, each proved and each stated in the history.
- **Symbolic flags and `cmap` (§6.2.11.6).** The restatement proves glyphs for all 256 codes.
  Extraction is not covered (V02, V03).
- **`/ToUnicode` at 2u/2a (§6.2.11.7.2).** Derived over shown codes. It refuses on an incomplete
  survey and is all-or-nothing per document. The population is the gap (V03, V04).
- **A stated loss where extraction changes.** The twin-code renaming (161/173 to `nonbreakingspace`
  and `softhyphen`) changes extracted text to ISO 32000-1's stated meaning, and the report names
  it (`twin_codes`). The photographed page is gated on no character being readable and names its
  text. The `cmap` restatement states nothing (V02).

## Not re-filed

Reviews 2320 (L02, L07, L11), 2331 and 2345 were checked. V04's outcome depends partly on the
second verdict, which 2320-L11 discusses; V04 is about the population the embedding reads, not
about the verdict.

## Not read

`type3_widths.rs` and `type3_glyphs.rs` in depth; `font_files.rs`'s re-keying of glyph indices;
`machine_cid.rs` and `cid_notdef_glyph.rs` beyond their `/CIDSet` handling; `photographed.rs`
beyond its module doc and gate.
