# 2324 — A redaction completeness audit against A834

A read-only round on main at `69ae222f4`, built nothing; worked in the worktree
`pdf-viewer-audit2`. It asked one question of `pdf_transform::redact`: after a redaction is applied,
can an adversary who receives the output find what the region held anywhere in the file? The
standard's words are §12.5.6.23's — a processor "shall remove all traces of the specified content",
and "[i]f a portion of an image is contained in a redaction region, that portion of the image data
shall be destroyed; clipping or image masks shall not be used to hide that data" — and the owner's
are `doc/questions/A834`'s: a redaction physically removes and never covers.

The findings are in [`2324-redaction-audit/findings.json`](2324-redaction-audit/findings.json),
in audit 2038's schema: **17 findings, 3 high, 8 medium, 6 low.** One owner question, Q1188.

## Method

The redaction module's comment and ADRs 3717, 3725, 2841 and 3928 were read here, with A834 and
§12.5.6.23. Four Sonnet subagents each answered a fixed list of carriers — text and structure;
images and patterns; annotations, fields and XFA; the document and the file — with
removed / kept / not looked, a line and a test. Every row that became a finding was re-read here
at the lines it cites, except where its `source` says otherwise (D10, D12, D15–D17 rest on a
subagent's census). Earlier audits' redaction findings (2315-E05, 2315-E10, 2038-T109) are not
re-filed. No `cargo` command ran.

## Each carrier, and what the removal does with it

| carrier | outcome | where / test |
|---|---|---|
| shown text codes, modes 0–7, hidden BDC text | removed (code by code; hidden marked-content text is still placed in the text layer) | `redact/text.rs`; `tests/redact.rs` `one_glyph_is_removed_from_the_middle_of_a_show_operator` |
| a removed run's width | kept as one TJ number per run (D15) | `text.rs:252-350` |
| inline property list `/ActualText` `/Alt` `/E` | removed; a named list holding them refuses the page | `redact/marked.rs:24` |
| structure `/ActualText` `/Alt` `/E` `/Phoneme` `/T`, ancestors | removed | `traces.rs:48-57`; `an_element_whose_content_was_reached_loses_its_phoneme` |
| structure attribute objects `/A` | kept (D13) | — |
| parent tree | carries no text; copies added for placement copies | `parent_tree.rs` |
| image samples, masks, soft masks, inline images, codec images | destroyed in the grid and re-encoded | `images.rs`, `inline.rs`; `redaction_is_removal.rs` |
| image `/Alternates` | removed with its variants | `redact.rs:4691-4703`; `an_image_carrying_alternates_loses_the_entry_and_its_variants` |
| image `/Metadata`, `/OPI` | kept (D05) | `redact.rs:4797-4810` |
| page `/Thumb`, `/PieceInfo`, `/LastModified`, `/Metadata`; catalog `/PieceInfo` | removed | ADR 3717; `tests/stale_private_data.rs` |
| painted paths, `sh`, shading patterns, located shading data | cut / destroyed | `paths.rs`, `shading.rs`, `located.rs`, `mesh.rs` |
| **tiling pattern cells** | **kept, hidden by the cut — a clip** (D01) | `shading.rs:203-228` |
| form XObjects, soft-mask groups, shared forms and images | entered and cut; a shared original stays for the page that draws it (D16) | `frames.rs`, `graphics_state.rs`, `undrawn.rs` |
| hidden-`/OC` form XObjects | the page is refused (D14) | `pdf-model content/xobject.rs:62-83` |
| fonts used only in the region, their `/ToUnicode` | kept (D11) | — |
| annotations whose `/Rect` meets the region, their popups, the `/Redact` annotations | written as null | `traces.rs:98-176`, `redact.rs:3719` |
| a removed annotation's payload (attachment, media) | kept where reached elsewhere (D12) | — |
| field `/V` `/RV` `/DV`, on the ancestors that hold them | removed | `traces.rs:250-300` |
| choice field `/I`, siblings' `/AS`, a kept sibling widget's `/AP` | kept (D03, D04) | — |
| XFA datasets value, template default, form packet | emptied, or the XFA taken whole | ADR 3789; `the_xfa_packets_stay_with_the_value_emptied` |
| scripts that restate a removed value | not looked (D10) | — |
| outlines, named destinations, embedded files, OCG names, document XMP, Info | carried and named by Warning — ADR 3725's decision, not a finding | `every_place_elsewhere_is_carried_and_named` |
| that search's reach | strings, and only `/Type /Metadata` or `/EmbeddedFile` streams (D07); silent when nothing reads back (D08) | `traces.rs:1130-1148` |
| document XMP thumbnails | not looked (D06) | — |
| article beads, page labels, `/IDTree`, `/Collection`, `/SpiderInfo` | carried; none holds the region's content, `/Collection` and `/SpiderInfo` strings are searched | — |
| incremental history, free list, unreferenced objects, object streams, hints | a full rewrite from the reachable graph: no `/Prev`, one `%%EOF`, fresh `/ID`, no object streams, no `/Linearized` | `pdf-syntax serialize.rs`; `redaction_is_removal.rs` `removed()` |
| encrypted source | refused without stated protection, re-encrypted with it (ADR 1162) | `an_encrypted_source_is_redacted_and_the_redaction_is_encrypted_in_turn` |
| a page the walk refuses | **its content written, and the output still written** (D02, Q1188) | `redact.rs:429-434`, `lib.rs:562` |

## The verification

There is no production check of the written file (D09): nothing re-opens the output, decodes every
stream and searches for the removed text or confirms the cleared samples. Two tests hold a whole-file
scan — `redaction_leaves_no_trace.rs`'s `hits` (raw bytes, every object's strings, every decoded
stream, five readings, the extracted text) and `redaction_is_removal.rs`'s `removed` — each over its
own fixture. Of the 144 tests in `tests/redact.rs`, 38 search the raw bytes for the secret (blind to Flate,
UTF-16 and hex) and 9 decode any stream; none runs the scan. Neither scan looks at images except where its fixture states the
samples.

## Findings, most serious first

- **D01 (high)** a tiling pattern's cell is never entered, so an image or text in it under the
  region stays in the file, hidden by the cut — the clip the clause forbids.
- **D02 (high)** a redaction with a refused page still writes its output, the refused page's
  content intact under an unapplied `/Redact` annotation (Q1188).
- **D03 (high)** a choice field's `/I` with its `/Opt` restates the removed value; sibling `/AS`
  states a removed button's state.
- **D04–D11 (medium)** a kept sibling widget's appearance still draws the removed value; a cleared
  image keeps its XMP and OPI; document XMP thumbnails; the search's stream reach is chosen by an
  optional `/Type`; an empty readback is a silent pass; no whole-output verification; scripts that
  restate a removed value; a subset font used only in the region.
- **D12–D17 (low)** an annotation's payload reached elsewhere; structure attributes; hidden-`/OC`
  forms refuse the page; a run's width; a shared original unnamed; clip-mode text.

## Fix groups, in order

1. **G5-partial-output** (D02), on Q1188's answer — the cheapest change, and it closes the case that
   writes the covered content in full.
2. **G4-verification** (D09) — a shared whole-file scan for every redaction test first, so every
   later fix lands under it; then the post-write self-check.
3. **G1-content-carriers** (D01, D05, D11, D13, D14, D17).
4. **G2-field-values** (D03, D04, D10).
5. **G3-elsewhere-search** (D06, D07, D08, D12, D16).
6. **G6-documentation** (D15).

## Read and not read

Read: the module comment of `redact.rs`, `shading.rs:200-228`, `traces.rs:44-62` and `1130-1150`,
`redact.rs:410-445`, `2090-2102`, `4686-4705`, `4790-4812`, `pdf-model content/xobject.rs:60-92`,
`tests/redaction_leaves_no_trace.rs:1-43` and `262-416`, A834, ADRs 3717, 3725, 2841 (heads),
§12.5.6.23, Tables 44, 234, 383 and 384. Through subagents: `text.rs`, `marked.rs`, `traces.rs`,
`traces/split.rs`, `parent_tree.rs`, `images.rs`, `frames.rs`, `graphics_state.rs`, `undrawn.rs`,
`located.rs`, `overlay.rs`, `xfa.rs`, `pdf-model xfa/redaction.rs`, the serializer.
Not read: `paths.rs`, `mesh.rs`, `deep.rs`, `type3.rs` and `forms.rs` beyond their comments (the
geometric cut's exactness is ADR 1195's and was not re-proved); ADRs 3845–3874 and 3925–3928
beyond their titles; the bodies of most of `tests/redact.rs`. Round 2306 was working in
`redact/` while this ran; its files are audited as of the branch point.
