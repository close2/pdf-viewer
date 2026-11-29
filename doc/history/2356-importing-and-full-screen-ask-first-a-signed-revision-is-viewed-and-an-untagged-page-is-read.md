# 2356 — Importing a file and taking the screen ask first, a signature's signed revision can be viewed, and an untagged page is read in drawing order

Session 2356, 2026-11-29. ADRs 3991 to 3993. Owner answers A1157, A1198 and A1193 (2026-11-28).

**A1157.** §12.7.6.4's import of a file beside the document and Table 29's `/PageMode
/FullScreen` have four levels on the menu's machine group, `ask` by default: `--import-data=` and
`--full-screen=`, `Act::ImportingData` and `Act::EnteringFullScreen`, `QUORRA_POLICY_IMPORT_DATA`
and `QUORRA_POLICY_FULL_SCREEN`. `policy::importing` and `entering_full_screen` decide; the native
windows and `quorra` carry it out, a `warn` or `refuse` sentence through `tell` so full screen
shows it (ADR 3981). `Presenting::hold` keeps a refused or asked full screen out and its
`/NonFullScreenPageMode` in. Launching a program and a scheme outside http, https and mailto stay
refused; `doc.print` stays excluded, its reason now A193's Tier 2 (ADR 3991). Tests: the policy's
four levels and words, the settings round trip, and `viewer-ffi`'s `document_acts_tests` — both
acts at every level in a real window, the full screen `yes`, and the status line at `warn`. They
failed with the policy planted to proceed.

**A1198.** `Command::OpenSignedRevision` opens the prefix `Comparison::signed_revision` holds
through the ordinary open, marks it `signed_view`, and refuses every edit and save on it;
`Query::Signatures` names each signature. Shift with `o` opens the next one in a tab titled `<file>
as <signature> signed it (read-only)` in all four windows; `quorra_signatures`/`quorra_signature`
and `QUORRA_ACT_SIGNED_REVISION` carry it on the C ABI, and the confined pipe carries both
(ADR 3992). Tests (`viewer-core` `signed_revision_view`): a two-revision signed file, the view's
page draws `Signed` where the current one draws `Changed`, a save refused, a missing signature
said. They failed with the current bytes planted in and the read-only gate off.

**A1193.** `PageStructure::drawn` carries an untagged page's text in §14.8.2.5.1 page content order,
or §12.4.3 article order where a thread has beads on the page; `tree::build_drawn` publishes it as
runs under the page node after a sentence naming the order and saying the author did not state it
(ADR 3993). Tests: `untagged_drawing_order` (both orders, none on a tagged page; failed with the
field planted off), two tree tests, and the census's `untagged pages publishing their text in
drawing order` with an un-ignored test on `tracemonkey.pdf`.

**Gates.** fmt 0, clippy `-D warnings --all-targets` 0 over the eleven touched crates; sandbox 0;
nextest `--lib --bins --tests` 2942 passed (the first run's ten failures were this change's counts,
act lists and this line, fixed); conformance 0; fuzz 0; rustdoc 0; launch 0, none outside.
Accessibility 101: 598 of 902 untagged pages publish their text, 0 inconsistent lines; the run
stops at `documents with structure`, 116 against 115, a tagged file in this machine's untracked
`doc/`, not this change. Left: the confined pipe's drawn text; review 2325's Y07.
