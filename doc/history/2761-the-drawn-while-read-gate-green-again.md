# 2761 — The drawn-while-read gate green again

2026-12-10, `pdf-viewer-lane5` on branch `round-2761` (ada6b3a74, `main` after round 2752).
ADR 6293; 6294 to 6300 unused; Q2262 unused.

**The bisect.** `drawn_while_read`'s pieces check on its four red files, per commit: `dc775699c`
holds all four; its child `a58d243fa` (round 2104, ADR 3119) fails `issue17929.pdf` and
`issue2391-2.pdf`, which is where the gate turned red; `031594701` fails the same two, and its child
`ece1ec81a` (round 2528, ADRs 4485 to 4488) adds `devicen.pdf` and `issue18816.pdf`.

**Three causes, all in the code (ADR 6293).** (1) The missing-`/FontDescriptor` sentence that Table
109 and §9.8.1 make a page owe was said on a fresh load only, so a page served the font from the
cache that outlives it drew a substitute in silence: the gate's second reading, and every later page
of a document. `say_what_the_font_owes` is now the one list both routes say. (2) A piece charged, as
the one copy of its stream's initial state, the state its spine composed at the cut (`devicen.pdf`:
its saved states 26 588 bytes more); `Composed::initial_bytes` carries the stream's own. (3) A
piece's shading builds were dropped with it (`issue18816.pdf`: colour tables 2 400 against 3 200);
`pdf_colour::shading::Cache::absorb` joins them, each key once. The gate's expectation stands: ADR
4485's figure is a function of the document, never of the division.

**Tests, each failing first.** `text_suite`'s `font_notes_on_every_page` (`[true, false]` before);
`drawn_while_read`'s `a_piece_charges_the_streams_initial_state_as_the_whole_reading_does` (1 872
against 1 768) and `a_mesh_painted_by_later_pieces_is_held_once_as_the_whole_reading_holds_it` (0
against 76). A first fixture, a piece giving back its spine's states, passed before the fix:
`run_from` already charges the stack a piece inherits, and the cause was the initial copy.

**Teaching.** Seven stamped stages re-read whole (form 5; glyph 1 and 3; page 3; text selection's
whole walk, 1 and 2): nothing untrue; glyph Stage 3 now names the one list. All seven stamped.

**Gates.** `final.sh` (`-p pdf-colour -p pdf-model`, with fuzz, the Windows lint and `pdf-model`'s
three gates-profile walks): fmt 0, clippy 0, bins 0, nextest 0, doc 0, conformance 0, fuzz 0,
windows 0, gates_bins 0, model_corpus 0, raster_golden 0, drawn_while_read 0 (974 documents;
84 first pages read in four pieces, each stating what the whole reading states). Its two stamps
are equal. No test fails, so none differs from `expected-failures-current.json`.

**Left, in order** (the brief's items 2 and 3, not started).
(1) The whole read's second decode of a page part the survey pumped: `hexadecimal_spans` fetches a
part's data that `record_content_span` never reads for a kept part with no inline image, and the
skip holds only where the pump logs what a whole decode logs, a premise to test first. (2)
`read_names` for streams the survey never opens or that hold inline images. (3) `note_shown`'s map.
