# 5415 — The confined GTK window writes only an update that extends the file

Session 2651. Status: **accepted, built**. It moves no ledger row. Code: `ConfinedWindow::saved` in
`crates/viewer-gtk/src/confined/saving.rs`. Test:
`an_update_that_does_not_extend_the_document_is_not_written`. Context: review 2385's W01 and ADR 4039
(`viewer_host::saving::saved_update`), ADR 5167 (the confined save).

## Decision

**A defect found while serving the fresh copy.** The confined GTK window wrote the worker's
`Event::Saved` bytes with `viewer_host::saving::saved`, the in-process writer, which trusts its bytes
because the in-process viewer made them. A worker's answer is untrusted; ADR 4039 made
`saved_update` for exactly this, checking that the bytes begin with the document's own as they are on
disk now — which §7.5.6 makes every update do — and `quorra-confined` has used it since. The GTK window
now uses it too.

## Consequences

A worker that answered a save with anything but an update of the file has nothing written, and the
window says why. The test failed with the window's old writer planted back and passed once it was
reversed (record 2651).
