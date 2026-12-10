# 2736 — A person's text whose `/DA` names no face is set in Helvetica

2026-12-10, `pdf-viewer-lane7`, `round-2736` on main `52b81155c`; ADR 6093.

- **Built, test failing first** (ADR 6093). A typed field value or a retyped note whose `/DA` has no
  `Tf`, or names a font that will not load or sets text vertically, was refused. A filled field kept
  the producer's stream with the old value; a retyped note lost its `/AP` (ADR 0304). Such a value is
  now set in `variable_text::FALLBACK_FONT` (the compiled-in Helvetica). The other `/DA` operators
  are kept, the stated size or auto-size is used, the font goes under a name `/DR` does not hold, and
  `Owed::SetInFallback` reports it. The file's own value keeps the refusal. Screen and file share
  `Request::persons`. `default_appearance_fallback.rs`: four tests failed before
  (`scratch/agent/r2736/failing-first.log`); the control passed before and after.
- **Found on the way**: `regenerate` laid out ADR 0112's stood-in font but left it out of the spliced
  stream's `/Resources`, so a saved file named a font it did not define. It is now written there.
- **§12.5.2's row**: the `/DA` half is met. Still `departed` on text no face this program may write
  covers, a stack decision (ADR 6069). §12.7.4.3's note says the choice.
- **Trap**: the "vertical" fixture (an `Identity-V` font with no program) is refused as *unusable*
  before the writing mode is read. Only the report showed this. The test was renamed, and no
  fixture reaches writing mode 1.
- **Read only, §12.7.8.3.3's appended page in the save** (Sonnet helper). Cost: ~250–350 lines.
  Move `pdf_transform::update`'s tree splice (~120 lines: `kids_of`, `ancestry`, `node_with`,
  `count_of`, `splice_into_tree`) down into `pdf-model`. Add a `write_appended_pages` that moves the
  carried `/Contents` into objects of its own, sets `/Parent` and writes `/Kids` and `/Count`. Name
  the template's widgets left out. Carrying the widgets with renaming is two to three times that.
- **Teaching**: `how-a-form-field-is-filled.md` Stage 5 (the fallback, the stand-in in the spliced
  resources), Stage 6 (the report) and the whole walk (unchanged) were re-read and stamped.

**Gates.** `final.sh` (`-p pdf-model`) twice. Run 1: conformance 100 on `repair_census`, two new defaults
unmarked, so they were marked and the stages restamped. Run 2 on the final source: fmt 0; clippy 0;
worker bins 0; nextest 0 (3476 passed); rustdoc 0; conformance 100 (530 of 531). The one failure was
this paragraph's absence; run alone after it, 0. Audit difference: none (0 against 0). The stamp's
`git diff` fails on the `doc/specs` symlink, so it hashed untracked files only.

**Ledger**: §12.5.2 `departed` before and after, with two tests added; §12.7.4.3 `implemented`
before and after. No owner audit file edited.

**Left**: Q2234's answer; §12.7.8.3.3's page written by the save (costed above); §12.5.6.23's
decoder past 24 bits; a writing-mode-1 fixture with an embedded program.
