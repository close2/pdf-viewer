# 5414 — The confined GTK window writes a copy encrypted afresh the worker made

Session 2651. Status: **accepted, built**. It moves no ledger row: §7.5.6's refusal and the copy are
`viewer-core`'s, unchanged. Code: `ConfinedWindow::fresh_copy_offered` and `fresh_copy` in
`crates/viewer-gtk/src/confined/archiving.rs`, `crate::host::fresh_copy_chooser` in
`crates/viewer-gtk/src/host/fresh_copy.rs`, `tools/conformance/test-support/keyed_on_no_id.rs`. Test:
`a_refused_save_offers_the_copy_and_this_side_writes_it`. Context: ADRs 4172, 4219 and 4331 (the
refusal, the copy and its two protections), ADR 5167 (the confined save).

## Decision

`doc/todo/15`'s second item. `Event::FreshCopyOffered`, `Command::SaveFreshCopy` (with revision 6's two
passwords, as `Command::Open` carries one) and `Event::FreshCopy` already crossed. The confined window
now puts the in-process chooser — made a free function, `fresh_copy_chooser`, with the question
`viewer_host::saving::fresh_copy_question` words — sends the answer to the worker's viewer, which writes
the copy, and writes the copy's bytes beside the document with `viewer_host::saving::fresh_copy`, which
writes only bytes that begin as §7.5.2 begins a file and never over anything.

**The fixture is shared.** The file keyed on no `/ID` that `viewer-core`'s test built for itself is now
`tools/conformance/test-support/keyed_on_no_id.rs`, which that test and this one include, so both layers
save into one file.

## Consequences

The test failed under a plant (the chooser's answer sends nothing) and passed once it was reversed
(record 2651). A copy is a whole new file, so there is nothing of the document's to check it against;
the header check is the one a host can make, as ADR 4219 says.
