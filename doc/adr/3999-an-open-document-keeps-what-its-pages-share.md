# 3999 — An open document keeps what its pages share: rasters, profiles and image reports

Session 2358. Status: **accepted**, with the budget put to the owner as `doc/questions/Q1283`.
Context: review 2327's G1 (H01, H02, H03, H09); `doc/questions/A1203`'s first half; CLAUDE.md
principle 2 and "On the tension between 2 and 4"; ADRs 0256, 0374, 0710, 1321, 1813.

## Measured first

`turn_path` had no row that could see the problem: every row turns onto a document the device
has not drawn. The new row is `generated/shared-resources.pdf` page 2, with `within = true`. The
gate writes the document from the committed `tests/fixtures/shared-photograph.jpg` and
`data/icc/GRACoL2006_Coated1v2.icc` (`tests/support/shared_resources.rs` says why it is not
committed). Its three pages draw one resource dictionary: a 2 000 x 2 000 `DCTDecode` photograph
in an `ICCBased` space under a `FlateDecode` `/SMask`, a 1 000 x 1 000 `FlateDecode` picture, a `cs`
fill in that space, and a `DeviceCMYK` fill under a GRACoL output intent. A `within` row's
`turn` and `seventh` are drawn on a device that showed page 1. Page 1 has been interpreted against
the same `FontCache` first (`frame_cost::Before::ThisDocument`).

Main's figures came from main's tree with only the harness added. They were taken as the
gate's own children (`turn_probe` with `PDFVIEWER_TURN_WITHIN=1`), run by hand and alternated
with this round's binary at loads of 9 to 20, in milliseconds:

| arm | turn | of it, interp | of it, transfer | seventh | step |
|---|---|---|---|---|---|
| main, 8 children | 137.9 to 267.5 | 130.4 to 256.4 | 5.1 to 9.8 | 135.8 to 271.1 | 10.3 to 17.1 |
| this round, 4 children | 1.66 to 1.84 | 0.17 to 0.32 | 0.74 to 0.95 | 1.12 to 1.24 | 10.4 to 11.3 |

The turn also fell in two steps that taught something. With the rasters and profiles kept, page
2's interpretation was still 9.7 ms. A profile showed `zlib` inflating at every `Do`, and the
cause was `image::short_of_its_grid`. It decodes a non-codec stream to count its samples, and it
did that at every `Do` of every page, beside a raster that was already held. The memo now holds
that report and the three others asked before a `Do` (`Interpreter::image_reports`). Page 2 then
interpreted in 0.15 to 0.4 ms, against 152 to 270 ms with nothing kept.

## The decision

**One memo per open document, `content::document_memo::DocumentMemo`, carried by the
`FontCache`.** A host already keeps a `FontCache` per document and hands it to every
interpretation, which is the lifetime the memo needs. Carrying the memo there costs one field. A
second per-document parameter would touch every `interpret_*` signature, every host and every test
that builds one. The cost is the name: `FontCache` now holds more than fonts, and its doc comment
says so.

**Created on first use.** A `OnceLock` is filled by the first image, `ICCBased` space or output
intent profile an interpretation asks for. A page of device fills never makes one
(`tests/document_memo.rs::the_memo_is_made_on_first_use`). Page one pays a lock and an `Arc`
clone per entry. Its samples are the allocations its own list holds.

**Keyed as the in-page memos are, the document in the key by lifetime.**
- A raster uses `RasterCache`'s key: the stream's allocation, the `/ColorSpace` entry, the fill
  bits and the `Conversion`. Only a stream an object names is kept, because an inline image is a
  page's own.
- An `ICCBased` space uses `icc_spaces`' key, (object, page group identity). Only a parsed profile
  is kept, because an `/Alternate` is read under the page's own output intent.
- An output intent profile is keyed by its `/DestOutputProfile` stream's object.
- An image's reports are keyed by (stream allocation, `/ColorSpace` entry). They are handed a
  dictionary holding that entry alone, the structural claim `RasterCache` makes for its decodes.

The memo binds to the document's `FileBytes` and holds them, exactly as `FontCache` does, so a
freed document's address cannot answer for the next one. A failed decode or parse is not kept.
`self.across` is `None` while §8.10.4 draws another document, so an imported page never rebinds
it.

**The device cache hits without a change to its key.** `render_raster` keys an upload by the
samples' address. A raster answered from the memo is the same `Arc`, so the address is the same
(`the_page_turned_to_draws_the_raster_the_page_before_decoded`). The turn's transfer fell from
5 to 10 ms to under 1.

**One budget, `MEMO_BUDGET` = 64 MiB, least recently used first across all kinds.** It is derived
from `RASTER_BUDGET`, the 64 MiB one interpretation may keep of its rasters (ADR 0374). A turn
needs the previous page's working set, so one working set is the smallest memo that answers every
turn whose shared images fit one page's bound. The owner's word is "1 GB is definitely too much,
below 10 MB is definitely ok" (ADR 0256), and this lies between, so it is `Q1283`. While a page is
on screen its entries cost nothing, because they are its own list's allocations.

**What is not built here, and why.**
- H03's tint transforms and `/TR` functions: their first measurement is a count within one page,
  so they belong to an in-page memo first.
- Shadings: `shading::Cache` charges its meshes to the page's list budget (`mesh_bytes_held`). A
  cache kept across pages would charge one page for another's meshes and change a refusal.
- H09's lexing of forms: unmeasured, and the review says to build it only above a few per cent.

## What it makes A1203's second half cost

Interpreting page N+1 while idle (A1203's second half, not this round's) now costs what N+1 does
not share with the pages already drawn. On the new row that is 0.2 ms, and read-ahead buys nothing
there. Read-ahead pays only on pages whose own images are unique, such as the photograph rows'
28 to 35 ms interp. Two consequences for that round:
- A speculative interpretation fills this memo and can evict what a turn back would hit. Its
  entries should be kept apart, or charged against the display-list cap A1203 names.
- The memo already keeps page N-1's rasters and profiles, within the budget. A turn back is then
  an interpretation of cached parts, plus a device upload where the device evicted it.
