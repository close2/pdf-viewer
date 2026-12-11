# 2813 — A host with no person to stop it states an allowance of nested content streams

2026-12-11, `pdf-viewer-lane7`, branch `round-2813` (8c3adc46f). The owner's A2239, option 2 (ADR 6709).

- **The setting** (`pdf-model`): `ViewState::set_form_entry_allowance`, a host's, `None` until one
  says otherwise. `Interpreter::run` charges every nested stream it enters (`admit_form_entry`): forms,
  glyph descriptions, tiling cells, soft-mask groups, appearances, once per placement read. Past an
  allowance the first entry is reported as `Unsupported::FormEntryAllowance(FormEntryRefusal
  { allowance, entries })` and no later one runs; `Interpretation::form_entries` is the figure and
  `past_form_entry_allowance` the question. A form ADR 4075 decides once is not charged.
- **The hosts**: `pdf_transform::Budget::form_entries`, default `HEADLESS_FORM_ENTRIES` (1 000 000).
  The render declines the page (`PageRefusal::FormEntries`), the redaction refuses it before its walk
  (the allowance threaded with `image_samples` as `Ceilings`, the Type 3 probe and the read-back
  included), `pdf-vfs` carries it across the open frame behind a presence byte and declines the
  page's text and raster. The viewer states none; ADR 1809 holds there. A page under an allowance
  is read whole, never in pieces, and pieces' counts are summed (`divide.rs`).
- **The default, measured**: `examples/form_entry_census` over `doc/pdf.js/test/pdfs` and
  `doc/corpora`, 9 188 pages: largest 4 182, none past 10 000; a million is about 240 times that and
  about three seconds of processor time. The corpus gate fails a page one past it.
- **Tests**: forty forms ending `0 g` refused by name at an allowance of 1 000 in `pdf-model`, the
  redaction, the render and `pdf-vfs` (text and raster), each in a bounded child; twelve levels with
  none read at all 4 095 placements, met at 4 095 and refused at 4 094; a chain decided once not
  charged; the window's own `first_read` charged nothing (`viewer-core`); the frame's round trip.
- **Teaching**: 17 stages of five walks re-read, page-lands Stage 3 again after `divide.rs`; none
  needed a change; all stamped.

No owner audit file edited; `expected-failures-current.json` unchanged (empty). Ledger: §8.10.1 implemented → implemented.

**Gates.** `final.sh` over the reverse dependencies of `pdf-model`, `pdf-transform` and `pdf-vfs`
(32 crates) and conformance, with audit-diff, fuzz and, at the gates profile, `corpus`,
`raster_golden` and `drawn_while_read`. A first run failed `drawn_while_read` (the pieces' counts
not summed), fixed; one run on the final source, stamps equal: fmt, clippy, bins, windows 0;
nextest 100 (9417 passed, 84 skipped; failed 2, expected 0, both conformance's); audit-diff, doc,
fuzz, corpus, raster_golden, drawn_while_read 0; conf 100 on the same two: this paragraph's
placeholder and Stage 3's stamp after `divide.rs`. Stamp and this paragraph only; conformance
alone rerun on them: exit 0.

**Left, in order.** (1) Nothing of A2239's. (2) Q2308's answer, then the stage it holds.

Trap: an allowance sent as a sentinel (zero for none) unbounds a host that meant zero; send presence.
