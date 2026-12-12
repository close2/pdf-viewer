# 2837 — pdf-syntax and pdf-font say why, and the signer sentence reads as words

2026-12-12, `pdf-viewer-lane6`, `round-2837` (`main` after 2835), the audit lane: 2315-E15's rest.

- **pdf-font** (ADR 6901): `NoPairs::Table(ReadError)` beside `Unreadable` — the one `map_err` and
  ten `GPOS`/`kern` readings that dropped `skrifa`'s refusal through `let Ok(..) else` or `Err(_)`;
  `StretchError::Cff` and `embed::Refusal::Cff` hold `CffError` (five sites);
  `NotEmbedded::NoShippedFace(FontError)` (two) and `NotEmbedded::NotFitted` beside
  `WidthsNotTheFaces` (one); `NotAsRead::Unreadable`'s sentence names the reader's refusal (four);
  `sfnt_draws_alike` answers `Apart::{Glyph, Count, Unread}` where it answered glyph 0 for a
  program that did not open and for two glyph counts. 38 counts and widths kept, each saying so;
  the Type 1 walk's `Stop` kept (its answer is what it found); `bidi`'s level kept (already said).
- **Silent default typed** (ADR 6902): a `GPOS` present and unreadable was read as no `GPOS`, so
  the face was kerned by `kern` or reported as stating no pairs; it is now declined with the
  reason, as every damaged record under `GPOS` already was.
- **pdf-syntax**: of its 16 sites none hid a cause a caller could use. 11 counts and widths say
  so (two with a repair class); a `SASLprep` refusal stays uniform (it names the secret's
  character); a poisoned lock and `TryReserveError` (`NoRoom` stays `Copy`) say why; an object
  stream's `StreamRefusal` is logged where met and read back by nothing; `serialize`'s carrier
  number cannot refuse. `write::real`'s `0` for a caller's non-finite value is a silent default
  left in place (`write::object` is public and infallible; no parsed value reaches it).
- **The signer sentence** prints `names::Unreadable` by its `Display`, and a new test reads it.
- **Stages my edits reached**: form 6 and its whole walk, page 1, signature 1–5 and its whole
  walk. The edits there are comments and one sentence's form; each stage was searched for the
  changed lines and names (none appear) and stamped — not re-read whole.

Ledger: no row moved. `expected-failures-current.json` unchanged (empty). No owner audit file
edited. Q2338 and ADRs 6903 to 6908 unused.

**Gates.** `final.sh` over the 33 reverse dependencies of the four crates edited, with
`audit-diff` and `fuzz`, one run on the final source (stamp `2137885f777cf768`): fmt 0, clippy 0,
bins 0, windows 0, nextest 100 (10 810 of 10 811), audit-diff 0, doc 0, fuzz 0, conf 100 on this
paragraph's placeholder alone (539 of 540). The nextest failure is viewer-confined's
`a_superseded_preparation_stops…` (35 threads, not 34), which passes 3 of 3 alone: `start`
drops a handle `is_finished` reports finished without joining it, so under load the thread is
still in `/proc/self/task`. `cargo nextest run -p conformance` on this record: 0 (540 of 540).

**Left, in order.** (1) Q2326's answer, then C07. (2) Q2312's answer, then `quorra-print`'s list.
(3) That thread-count race (`viewer-confined`'s `Preparing::start`). (4) `write::object`'s
non-finite real. (5) A document opened after launch is prepared nowhere. (6) Q2302, ADR 6614.
