# 6261 — A font's repairs are said by every page that selects it

Session 2757. Status: **accepted** and **built**. Context: CLAUDE.md principle 1 (no silent error
swallowing); trap 5; ISO 32000-2 §9.9, §9.6.2.1, §9.10.3; review 2194 finding T04; ADR 3477 (one
channel for every repair), ADR 3565 (`pdf-font` records its own), ADR 6213 (the page's report says
a repair). Code: `crates/pdf-font/src/repair.rs` (`noted`, `logged_by`),
`crates/pdf-font/src/loading.rs` (`LoadedFont::load`, `metrics_only`, the `repaired` field),
`crates/pdf-font/src/loading/findings.rs` (`LoadedFont::repaired`),
`crates/pdf-model/src/content/font.rs` (`Interpreter::say_font_repairs`). Tests: `pdf-model`
`content_suite` `repair_classes::a_font_repair_is_said_by_every_page_that_selects_the_font`;
`pdf-font` `repair::tests::a_nested_load_hands_its_classes_to_the_load_around_it`.

## Context

`pdf-font` logs each tolerance of a font it reads — a collection cut to one face, unstarted
hinting, rewritten Font DICTs, a malformed `/Widths` — on the document's channel, which the
validator reads. The page's report (`Interpretation::repaired`, ADR 6213) never said them: a font
is loaded once and drawn by many pages, and the interpreter did not know what the load had logged.
Plant on this base: two pages selecting a font whose `/Widths` holds a name reported `[[], []]`.

## Decision

1. **The loaded font carries its classes.** `LoadedFont::repaired` is every class logged while it
   was loaded, each once, in `RepairClass`'s order. `load` and `metrics_only` gather them;
   `substitute_for_unreadable` goes through `load`.
2. **Gathered by the thread, for the extent of the load.** `noted` — the one call every repairing
   reader in the crate already makes — also adds the class to a thread-local set that `logged_by`
   opens and closes around a load, nested loads handing theirs outward. The readers already hold
   the document and log there; a second sink as a parameter would be threaded through every reader
   between the loader and the repair, used only to pass it on. A diff of the document's log would
   be wrong twice: the log is shared by every thread drawing a page, and it keeps one entry per
   class and site, so a second load of the same font would hear nothing.
3. **Said where the page's other font notes are said**: at the first `Tf` of a page that selects
   the font, whether it was loaded for that page or served from the cache that outlives it
   (`cached_font`), so once a page a font. Not logged again; the load logged it at the font's site.
4. **Two classes are left out**, because the page already says their fault in words of its own
   (ADR 6213's decision 3): `font/to-unicode-past-a-bound` (the `/ToUnicode` limit) and
   `font/program-unreadable` (the refusal naming the substitute face).

## Consequences

- A repair made while a glyph is drawn rather than loaded (`font/truetype-glyph-instructions-
  failed`, asked at the end of a page by `take_instructions_failed`) is not on the loaded font; it
  is logged on the channel where it is met, as before.
- A load that fails and is followed by a substitute or a metrics-only font keeps only what the
  second construction logged; the failure itself is the page's refusal.
