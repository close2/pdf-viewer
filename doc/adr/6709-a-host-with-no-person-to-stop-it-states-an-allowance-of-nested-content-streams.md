# 6709 — A host with no person to stop it states an allowance of nested content streams

Session 2813. Status: **accepted** and **built**. The owner's `doc/questions/A2239` (option 2 of
`Q2239`). Context: ADRs 1809 (no count of operators refuses a page), 4075 (a form that can leave
nothing is decided once), 6109 (a form that ends inside an unpainted path is decided once), 6056
(the redaction's walk bound); `CLAUDE.md` principle 3. ISO 32000-2 §8.10.1.
Code: `pdf-model`'s `content/run.rs` (`Interpreter::admit_form_entry`), `content/report.rs`
(`FormEntryRefusal`, `Unsupported::FormEntryAllowance`, `Interpretation::form_entries`,
`Interpretation::past_form_entry_allowance`), `view/settings.rs`
(`ViewState::set_form_entry_allowance`), `content.rs` (`HEADLESS_FORM_ENTRIES`); `pdf-transform`'s
`Budget::form_entries`, `render.rs` (`PageRefusal::FormEntries`), `redact.rs` (`Ceilings`,
`interpret_allowed`); `pdf-vfs`'s `wire.rs` (the open frame) and `worker.rs` (`page_text`).
Instrument: `pdf-model/examples/form_entry_census.rs`.

## 1. The decision

k forms each placing the next twice are 2^k placements over k streams. Where the forms state
anything ADR 4075 does not admit deciding once — `0 g`, a `gs`, an empty marked section — the
interpreter reads every placement: time doubles a level and memory stays flat (ADR 6109's table),
so no memory bound ends it, and forty levels in a few kilobytes are about 34 days. ADR 1809 §4
leaves such a page to the person watching its progress. The owner's answer to Q2239 is that **a
host with no person to stop it** — `pdf_transform`'s redaction and render, and `pdf-vfs` — states an
allowance of nested-stream entries, and a page past it is refused by name. The interactive viewer
states none, and ADR 1809 is unchanged there.

- **The setting is the host's, carried by `ViewState`**, beside `paper` and `purpose`: the state
  is the one channel by which anything outside the file reaches the interpretation, and no entry
  of any document reaches this one. `None` until a host says otherwise.
- **What is charged is every nested content stream `Interpreter::run` enters**: forms, glyph
  descriptions, tiling cells, soft-mask groups and appearance streams, once per placement that
  reads them. One door, for `MAX_FORM_DEPTH`'s reason: a fan-out needs only some stream that
  places another twice, and a Type 3 glyph showing two glyphs of another Type 3 font is one too. A
  form ADR 4075 decides once is not read at its placements, so it is not charged at them. The
  page's own content is not a nested stream and is bounded by its bytes (ADR 1809 §3).
- **The refusal**: the first entry past the allowance is reported as
  `Unsupported::FormEntryAllowance(FormEntryRefusal { allowance, entries })`, and it and every later
  entry is not run, so the work after it is the bytes of the streams already open. What was drawn
  stops there, so each host refuses the page rather than writing it short: the render declines it
  (`PageRefusal::FormEntries`), the redaction refuses the page (A1188's default writes nothing),
  and `pdf-vfs` answers `WorkerError::Declined` for the page's text and its raster. The sentence is
  `FormEntryRefusal`'s `Display`, the same in all three.
- **A page under an allowance is read whole, never in pieces** (`content/divide.rs`): pieces read
  at once would each count from nothing against it. Without one the pieces' counts are summed, so
  the figure is the page's either way.
- **Where the hosts take it**: `pdf_transform::Budget::form_entries`, beside `max_pixels` and the
  parse limits; `pdf-vfs` carries the whole budget across its open frame, the allowance behind a
  presence byte so that every `u64`, zero included, crosses as stated.

## 2. The default, and the measurement behind it

`form_entry_census` interpreted every page of `doc/pdf.js/test/pdfs` and `doc/corpora` — 1 477
documents, 9 188 pages, 89 s — under a ceiling of 10^8. The largest count on any page
is **4 182** (a poster in `format-corpus/jhove-errors/PDF-HUL-71`), then 4 044, 3 345, 1 376, 1 327;
five pages pass 1 000 and none passes 10 000. `HEADLESS_FORM_ENTRIES` is **1 000 000**: about 240
times the largest honest page, and at ADR 6109's 2.7 µs a placement about three seconds of processor
time for a page that spends all of it, where forty levels would have spent a month. The corpus gate
(`pdf-model/tests/corpus.rs`) fails where page one of any document passes it.

## 3. What it costs

A real page past a million nested-stream placements is refused by the headless hosts, by name, and
drawn by the viewer; a host that needs more raises its `Budget`, and `None` restores ADR 1809's
rule there too. The redaction's own walk bound (ADR 6056) still stands beside this one: it charges
the bytes the walk reads, which this does not.
