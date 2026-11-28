# Round 2298 — a form starts from the leading its `Do` left in force

An audit-lane round in `pdf-viewer-audit`: three carried items. ADRs 3893 to 3895.

**The leading through the survey** (ADR 3893, ADR 3828's construction). The survey's `State`
carries Table 103's leading (0 at a page, `TL`, `TD` as `-ty`, single precision, `q`/`Q`, lost
past 256 saved states); a form reached by `Do` records it (`OpenedStream::leading`), and a second
`Do` on the same page under another leading — or another colour space — clears its record.
ADR 3801's condition is decided per operator from the grammar classes the survey already
computes, the rule `as_drawn` applies itself. `as_drawn` starts a form from the record. Tests: a
form's `T*`, `'` and `"` after a cut written enclosed at `10 86` (and after `q 30 TL Q`); two
leadings and a repaired `/N TL` stay refused; the survey's records for nine pages and a nested form.

**A glyph whose instructions fail** (ADR 3894). Probe: `skrifa`'s lenient hinted draw never
returns a glyph program's error, so the unhinted fallback was unreachable and the failure silent.
The draw is pedantic; a failing glyph is drawn from its `glyf` outline, typed
(`InstructionsFailed`), and at the page's end each loaded font hands over its new failures
(`take_instructions_failed`): named in the report once per font and glyph, and logged once as
`font/truetype-glyph-instructions-failed` (section 5.1). A first check per glyph shown put
`opt_demo.pdf`'s counted frame at 3186.155 (band ..3183); page one now pays nothing per glyph.
Tests: `pdf-font` (drawing, type, once) and `pdf-model`'s `unhinted_glyphs` (note, log).

**The matte route** (ADR 3895, record 2289's question). Callers: `render-cpu` and
`render-raster`'s finishing pass only; `pdf_model::content::separate` always sets the press
conversion with the spot planes. `matte` and `resolve_over_device` are removed;
`set_spot_planes` takes the conversion; the confined codec refuses spot planes without one.

**Ledger.** 9.3.5, 8.10.1 and 9.6.3 `implemented` before and after, gaining code and tests;
10.8.3 unchanged.

**Pages.** `fixed_documents` 0: the DFKai-SB page (`7803013.pdf`) draws ink 18.766 in its band with
no report, so its real programs run pedantically clean.

**Gates.** Rebased on 3aacf6bc2. Over `-p pdf-archive -p pdf-model -p pdf-font -p pdf-render -p
render-cpu -p render-raster -p conformance -p pdf-transform -p viewer-confined`: fmt 0, clippy 0,
`pdf-sandbox` 0, nextest (`xvfb-run -a`) 6901 of 6901, so none against the empty manifest; rustdoc
(pdf-model, pdf-font after the fix) 0, fuzz 0, conformance 0 (485); `raster_golden` 0 (held
974, moved 0); turn 0 (33 judged, 0 outside); launch 0 (36 banded, 0 outside; `opt_demo`'s
frame 3178.490, main's 3178.102). One launch had `PDF20_AN001-BPC.pdf`'s peak_anon_mib at 6.559
(band ..6.5); main gave 5.820 and a repeat of this tree 5.738, so it was the run's.
