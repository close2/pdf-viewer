# 6693 — Links and remote documents are acts of the restrictions menu, in every window

Session 2811. Status: **accepted**. Context: CLAUDE.md principle 3 (*A document's restrictions are the
reader's to set*: four levels a host can supply, and the interface offering them is in scope); review
2316 finding R05; ADRs 1155, 1227, 1331, 2040, 6637. Code: `crates/viewer-host/src/restriction.rs`
(`Act::OpeningLinks`, `Act::OpeningRemote`, `ActLevel::Links`, `ActLevel::RemoteDocuments`,
`Restrictions::links`, `Restrictions::remote_documents`), `crates/viewer-host/src/native_window.rs`
(`standing`, `WindowState`), `crates/viewer-host/src/native_window/requests.rs` (`link`, `remote`),
`crates/viewer-gtk/src/host/restrictions.rs`, `crates/viewer-ui/src/bin/quorra.rs`,
`crates/viewer-ui/src/bin/quorra/app.rs`, `crates/viewer-ui/src/bin/quorra/dispatch.rs`,
`crates/viewer-ui/src/bin/quorra-confined/permissions.rs`. Tests:
`restriction::tests::links_and_remote_documents_are_acts_with_their_four_levels` (viewer-host);
`window::opening_tests::refuse_picked_in_the_menu_refuses_the_next_link_without_a_question`
(viewer-ffi); `permissions::tests::launch_menu_changes_the_policy_without_a_worker` (quorra-confined).

## Context

`--links=` and `--remote-documents=` had four levels each and no control in any window: `Act::ALL`
held eight acts and neither of these, and `WindowState` (and `quorra`'s `App`) held the two levels as
fields of their own that only a command line or `quorra_settings_set` reached, before a window
existed. A reader who launched from a desktop, or through the C interface's host, and wanted `refuse`
instead of the default `ask` had no way. ADR 1155 §5 kept links off the restrictions menu because a
menu entry "would have put two opposite directions under one heading"; ADR 1331 then made the third
group, *what a document may ask this machine to do*, whose levels run with the permissive end last —
the direction both of these already run in. The premise held. Failing first: both tests did not
compile, `Act::OpeningLinks` and `ActLevel::Links` not existing.

## Decision

- **Two more acts under `MACHINE`**, last in `Act::ALL` so that no row an existing host found by
  position moves: `OpeningLinks` ("handing a link's address to another program", §12.6.4.8) and
  `OpeningRemote` ("opening another document a document names", §12.6.4.3). Their levels keep their own
  words, `refuse`, `ask`, `warn`, `open`, through `ActLevel::Links` and `ActLevel::RemoteDocuments`.
- **`Restrictions` carries both**, `ask` until a person or a command line picks another — the
  defaults `--links=` and `--remote-documents=` already had — and `native_window::standing` folds the
  command line's into it. `WindowState::links` and `remote_documents` are gone: `requests::link` and
  `requests::remote` read `restrictions.links()` and `restrictions.remote_documents()`, so the GTK and
  Qt windows and the C interface's window, which all draw `Restrictions::rows`, offer both and obey
  the one picked. `quorra` does the same with its `App`; `quorra-confined`, whose card offers only the
  acts it performs itself, offers these two after the launch's and the media's.
- **`told` answers `None` for both**: handing a URI over and opening a file beside are the host's own
  acts, read where the host does them, and the viewer is told nothing (ADRs 1291, 1331).
- **The C ABI gains no number.** The menu crosses as rows read by index
  (`quorra_window_restriction_count`, `_read`, `_choose`), so a host that draws them draws ten more;
  `QUORRA_POLICY_LINKS` and `QUORRA_POLICY_REMOTE_DOCUMENTS` already set the starting levels. ADR 1144
  §5's rule — a number is never reused or renumbered — is kept by adding none.
- **A document never sets either.** The levels come from the command line, the settings handle and
  the menu, every one of them the reader's.

## Consequences

- The GTK window that runs its document in the confined worker (`viewer-gtk`'s `confined.rs`) has no
  restrictions menu for any act, and reads both levels from its command line as before.
- The menu is ten rows longer in every window.
