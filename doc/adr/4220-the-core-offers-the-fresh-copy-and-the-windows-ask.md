# 4220 — The core offers the fresh copy, and the windows ask before writing it

Session 2446. Status: **implemented**. Context: ADRs 4172 and 4219; ADR 4191's owed-record
pattern for a toolkit's own dialogue.

## Decision

- `pdf_model::view::ViewState::save_with(document, Saving)` writes the same gathered edits as
  §7.5.6's update (`Saving::Incremental`) or as a whole copy (`Saving::FreshCopy(entropy)`).
  `SaveError::offers_fresh_copy` is ADR 4172's refusal.
- `Command::Save` answers that refusal with `Event::FreshCopyOffered { refusal }` instead of a
  report. Nothing is written and the dirty mark stands. `Command::SaveFreshCopy` passes the same
  restriction level as a save (`Held::Save { fresh_copy }`). It answers `Event::FreshCopy { bytes }`,
  and clears the mark as `Saved` does.
- **The copy is never written unasked.** A whole copy does not keep the producer's bytes under the
  edits, so the person chooses it. GTK uses a modal window, Qt a `QMessageBox`, and the C ABI the
  owed record `QUORRA_OWED_FRESH_COPY`, answered by `quorra_window_fresh_copy`. The Windows host
  shows that record as a `ContentDialog`. All of them use `viewer_host::saving::fresh_copy_question`'s
  words. The winit and confined windows have no dialogue, so they say the refusal and where a copy
  can be made.
- The copy is written beside the document as `<stem>.fresh-copy.pdf`. It never goes over a file,
  and only bytes that begin with `%PDF-` are written, because a copy has no original bytes to check
  a worker's answer against.
- The wire codes are event 33 and 34 and command 64 in `viewer-confined`. The C ABI codes are
  `QUORRA_EVENT_FRESH_COPY_OFFERED` 34, `QUORRA_EVENT_FRESH_COPY` 35, `quorra_save_fresh_copy`,
  and owed kind 21.
