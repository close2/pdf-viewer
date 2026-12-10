# 2686 — Clause 7's settled rows read again from §7.2, and the last unit-square citations

2026-12-10, `pdf-viewer-lane7` on branch `round-2686` (f9cb40cf0, `main`).

**The order.** `reading_order -- 7 8 9 11` from §7.2: ranks 22 to 47, each clause read in the PDF and its note
checked against the code. §8.6 and §8.9 (ranks 20–21) were read true by round 2682 and were skipped.

- **Read and true**: §7.2, §7.11.1, §7.11.2, §7.11.2.2, §7.11.6, §7.12.1, §7.12.2.
- **§7.2.1, §7.3.1**: new `spec_basic_objects.rs` tests — a string and a name that are not UTF-8 keep their bytes
  (a lossy `from_utf8` in `parser.rs` failed it), and the nine basic types each read as their own (a real read as an
  integer failed it). §7.3.1's note and `object.rs`'s module comment said what the comment *used to* say; gone.
- **§7.3.4**: its quotation is §7.3.4.1's (a bare heading); "Annex C's limit" — Annex C states no string figure,
  `max_string_len` is this tree's, in `parser.rs`. **§7.3.4.1**: the audit test that both forms meet it named.
- **§7.5**: "`xref.rs` is all of it" — six files read the structure, `version.rs` the header; the linearized test named.
- **§9.1**: "a text object, a font, an encoding, a glyph, a position" is not the clause's map (text state, text
  objects and operators, font data structures); `content/text.rs` and `pdf-font`'s `encoding.rs` named.
- **§7.10.1, §7.10.3**: a whole test file stood as evidence; the owner's `functions_spec_audit.rs` tests named.
  "The most frequently evaluated function in the corpus" is a count, gone. **Found**: Table 40 makes `/N` required,
  and `function.rs` reads a missing one as 1 with no report — lane 6's file this round, left below.
- **§11.2**: "`Command::Group` as the one nested command" — `Command::Shaped` nests too; "one alpha … ADR 0027
  argues from `/AIS`" — `/AIS` is read now and knockout keeps the shape (ADR 1319). Three backends named.
- **§7.12**: a corpus count, gone. **§7.12.4, §7.12.5, §7.12.6**: the quotations are Table 49's, now said;
  §7.12.6 "this reader has no network (ADR 0014)" — ADR 0014 is the image codecs; Issue #732 makes `/URL` required.
- **§7.11.2.1, §7.2.4, §9.8.3.2**: history and corpus counts in notes, gone. **§7.11.5**: "a document … gets
  nothing" — a `/GoToE`'s URL root is handed to the host as a request now (`target_root`).
- **§8.5.1**: `degenerate.rs` is `pdf-render`'s, and the initial-clip `shall` is §8.5's row's (ADR 0447).
- **§8.8.1**: its quotation is §8.2's; `missing_resources.rs`'s two `Do` tests named.

No status moved. **The sweep**: `render-cpu`'s `image.rs` and `encode.rs`, and `pdf-transform`'s `redact.rs` and
`tests/redact.rs`, cited §8.9.5 or §8.9.5.2 for the unit square; they cite §8.9.4. `tests/archive/photographed.rs`
(lane 4's) still does. **§8.9's code list**: round 2681 is not on `main`; untouched.

**Gates.** `final.sh` over `pdf-syntax`, `pdf-transform` and `render-cpu` (bins with `pdf-transform`'s worker,
and `platform-check --lint x86_64-pc-windows-gnu` for `pdf-syntax`): fmt 0, clippy 0, bins 0, nextest 0 (2492 run,
2492 passed; `audit-diff.py`: failed 0, expected 0), doc 0, platform 0; no fuzz check (no public type changed).
Conformance failed this paragraph alone, and is 0 after it.

**Left, in order.** (1) `reading_order -- 7 8 9 11` from rank 48 (§9.2.2, 13ef239fa). (2) `function.rs`'s missing
`/N` read as 1 in silence (Table 40), for the round that holds `pdf-colour`'s `function.rs`. (3)
`tests/archive/photographed.rs`'s §8.9.5 unit square, lane 4's. (4) §8.9's code list once round 2681 is on `main`.
