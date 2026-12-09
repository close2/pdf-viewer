# 5318 — The confined window opens §O.2.1's embedded document in a tab of its own, from its bytes

Session 2639. Status: **accepted, built**. The ledger row for §O.2.1 keeps its status (`implemented`)
and gains the two tests below. Code: `crates/viewer-gtk/src/confined/files.rs` (`extracted`, `unpack`,
`open_embedded`, `replaced`), `crates/viewer-gtk/src/confined/tabs.rs` (`Strip::open_held`),
`crates/viewer-gtk/src/confined.rs` (`ConfinedWindow::embedded`, `bytes`, `Confining::embedded_documents`),
`crates/viewer-gtk/src/bin/quorra-gtk.rs`. Context: ADR 1331 (the embedded-documents level), ADR 5166
(one document, one worker), ADR 5301 (`Event::Extracted` through the worker), `doc/todo/15` row 1.

## Context

§O.2.1, Table Annex O.3's `ef`: "the PDF processor shall open the embedded file contained within the
EmbeddedFiles name tree identified by name". The worker's viewer extracts it and sends the bytes as
`Event::Extracted` with `Extraction::Fragment`; the confined window's tabs opened only by path, so it
said the act was unserved.

## Decision

- **The tab holds the bytes, not a file.** `ConfinedWindow::embedded` keeps the extracted document as
  `Arc<[u8]>`, which `bytes()` hands to the worker as `FileBytes` — for the first open and for a restart
  — instead of reading `path`. Nothing is written to disk to open it. The tab's `path` is
  `viewer_host::Named::embedded`'s name beside the holder, the one the in-process window gives it, so a
  save is written beside it by `viewer_host::saving::saved` and never over a file, and an import
  resolves against the holder's directory. A remote go-to that replaces the document in that tab
  clears the bytes.
- **Decided as the in-process window decides it**: `viewer_host::may_open_extracted` at
  `--embedded-documents=` (`Confining::embedded_documents`) — open, open with the level's warning, ask
  with GTK's question window, or refuse out loud. What followed `ef` in the fragment is the new tab's
  own fragment.
- **Opened from an idle**, in front: the bytes arrive inside the exchange, with the holder borrowed,
  and the strip's switch hands the device lane over from the holder.

## Consequences

- The embedded document is in a worker of its own, so it is bounded and restarted alone. It is not
  opened with its holder as a parent, so a collection inside it is its own, not its holder's.
- Test: `an_embedded_document_named_by_ef_opens_in_a_tab_of_its_own` (two tabs, the embedded one in
  front, named `inner.pdf` beside its holder, its bytes held, both its pages counted) and
  `an_embedded_document_refused_is_said_and_opens_nothing`. Planted: the idle opening nothing fails the
  first at "answered the fragment's ef".
