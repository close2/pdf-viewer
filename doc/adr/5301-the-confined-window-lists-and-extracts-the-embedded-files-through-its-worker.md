# 5301 — The confined window lists, previews and extracts §7.11.4's embedded files through its worker

Session 2637. Status: **accepted, built**. The ledger rows for §7.11.4, §12.3.5 and §12.3.6 keep their
status (`implemented`), and their code and test lists gain the confined window's. Code:
`crates/viewer-host/src/panel.rs` (`ListedFile`, `files_panel`), `crates/pdf-model/src/attachment.rs`
(`compressed_size`), `crates/viewer-confined/src/protocol/panels.rs` (`Attachment::compressed_size`,
`MAGIC` `PDFVCF22`), `crates/viewer-gtk/src/confined/heard.rs` (`Listed`, `Heard::file_rows`,
`collection`, `previews`), `crates/viewer-gtk/src/confined/panels.rs` (`show_the_files`,
`dedicate_to_the_collection`, `preview_sink`, `hold_the_previews`), `crates/viewer-gtk/src/confined/files.rs`
(`extracted`). Context: ADR 5189 (the panels of one answer), ADR 5294 (rows asked as GTK binds them),
ADR 1871 (the worker links no host crate), ADR 5006, `doc/todo/15` row 1.

## Context

The in-process window builds the files panel from `pdf_model::attachment::Attachment`, which holds
the file's stream. The worker sends `viewer_confined::Attachment`, which carries no stream, so the
host's row functions could not take it. Table 155's `CompressedSize` was the only column that read
the stream.

## Decision

1. `viewer_host::panel::ListedFile` is the listing the row functions read: the key, the name, the
   description, the media type, the sizes and the dates. The model's `Attachment` implements it in
   `viewer-host`. The confined type implements it through the newtype `heard::Listed`, because
   `viewer-confined` may not depend on a host crate (ADR 1871). `file_rows` and `collection_rows` keep
   the model type in their public signatures and call private generic functions.
   `panel::files_panel` builds the whole panel, the tree or a §12.3.5 collection, and both windows
   call it, so a row is the same on both sides of the pipe.
2. Table 155's compressed size is read by `pdf_model::attachment::compressed_size(&Stream)` in the
   worker and crosses as `Attachment::compressed_size`. The wire format changed, so `MAGIC` is now
   `PDFVCF22`.
3. The panel is asked with the other panels when it is shown (ADR 5189). A preview is asked per key
   in the next batch (`Batch::previews`). It is held when its exchange arrives, and the files slot is
   rebuilt from the held rows. A collection whose Table 158 `/View` is `N` hides the page, as in process.
4. Extract sends `Command::Extract`. `Event::Extracted` is written by `viewer_host::saving::extracted`,
   the in-process writer, under a cleaned name and never over an existing file.
5. **Table 45's `/CheckSum` is not checked again on this side.** The worker's viewer holds the decoded
   stream, checks the sum, and reports the result as `Event::Reported` beside the bytes
   (`viewer-core/src/viewer/media.rs`). Checking it here would compare two values that one process sent.

## Consequences

The test `the_files_panel_through_the_worker_is_the_in_process_panel` compares the confined rows with
`files_panel`'s rows in process, including the `CompressedSize` cell. It compares the preview's samples
and checks that Extract writes the file beside the document. With `compressed_size` planted as 0, the
test fails at the row comparison. Two things are still owed, in `doc/todo/15`. First, §12.3.5's "shall
present" a collection when the document opens: the confined window asks for panels only when they are
shown, so `/View N` takes effect when the panel is shown, and Table 29's `/PageMode` waits for a
presentation at opening. Second, §O.2.1's `ef` opening an embedded PDF in a tab: tabs open by path, so
it is named and not served.
