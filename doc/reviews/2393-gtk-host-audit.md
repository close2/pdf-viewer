# 2393 — The GTK host audited

A read-only audit of main at `7c762306c`. It built nothing and ran no gate. I worked in the
worktree `pdf-viewer-audit5`.

The question is how the GTK window behaves for a reader using it: what its keys and commands
do compared with the shared rows, whether every report the core makes reaches a person, the
restriction levels, text input, scaling, the line between the main loop and worker threads,
accessibility, what it hands to a portal or another program, and what it does at launch. The
evidence is the code in `crates/viewer-gtk` and the parts of `viewer-host` it calls. GTK 4.18.6
and GLib 2.84 (the versions on this machine) were read where the finding depends on what the
toolkit does. Each finding names the failing test a fix round writes first.

The findings are in `doc/reviews/2393-gtk-host-audit/findings.json`, ids `2393-H01` to
`2393-H13`: **13 findings: 8 medium and 5 low.** None duplicates reviews 2307 to 2390. Reviews
2325 (accessibility), 2342 (hosts), 2372 (printing), 2375 (form interaction) and 2339 (media)
were checked finding by finding.

## The findings

| id | severity | one line |
|---|---|---|
| H01 | medium | A Table 22 bit 12 refusal of print-to-file is overwritten by "printing cancelled": `run` returns `Cancel` after `operation.cancel()`, and the closing sentence replaces the refusal. |
| H02 | medium | A page that cannot be drawn for print is said, the job goes on with a blank sheet, and the window ends on "the print job was sent". |
| H03 | medium | The launch's refusals (unreadable trust-anchor, trusted-list and target directories, reference refusals) reach only the terminal (`Refusals::Terminal`). The C window says them in the window. |
| H04 | medium | An assistive technology's refused click, an action not carried out, and a field with no control all go only to standard error. A screen-reader user hears nothing. |
| H05 | low | A refused toggle (read-only, NoToggleToOff) goes only to standard error in GTK, where Qt says it in the window. |
| H06 | medium | The link question shows the document's URI raw. Bidi formatting characters and control characters can make it show a host other than the one handed over. |
| H07 | low | When `xdg-open` fails for a link or a launched file, the failure reaches standard error only. The portal path has a `told` handle for this; the link path does not. |
| H08 | low | The device's wake runs `invoke` before `g_application_run` has the context. GLib then runs it inline on the device thread, and a collision makes the application exit with 1. |
| H09 | medium | Keypad keys are not mapped, and on a non-Latin layout no letter binding matches. Qt and winit take both, and GDK's own matcher falls back to another layout. |
| H10 | medium | A read-only field becomes an insensitive control: dimmed, unfocusable, not copyable. `READ_ONLY` and `REQUIRED` never reach GTK's accessibility tree. |
| H11 | medium | A floating media window takes the document's `/D` unbounded (up to i32::MAX logical pixels), unresizable under `/R 0`, at the whole scale rather than the fractional one. |
| H12 | low | The file choosers drop a portal failure and a non-local choice without a word, treating both as a dismissal. |
| H13 | low | An attachment preview bound while the host is busy is never asked for again. Page rows are. |

**The pattern.** Eight of the thirteen (H01 to H05, H07, H12, H13) are one thing: a sentence that
exists in the code but never reaches a surface a person reads. `say` replaces a one-line label,
and the terminal is not a surface for a desktop launch. The two print findings are the sharpest
cases. H01 hides the restriction's own refusal, and in H02 the job's result contradicts what
actually printed.

**Document-chosen data at a hand-off.** The brief asked about portals and other programs first.
What a document chooses reaches another program in three ways, and each was read: a URI to
`xdg-open`, a media file or URI through `gdbus` to the OpenURI portal, and an initial folder to
`GtkFileDialog`. The portal call quotes its argument in GVariant's text format (`gvariant_string`),
so `gdbus` cannot read a URI as anything but one string. `xdg-open` takes one argument after a
scheme check, so a leading `-` cannot reach it. The file chooser's folder is the reader's own
document's directory. The gap is in what the *person* is shown before the hand-off (H06), and in
geometry a document states for a window of this program's (H11).

## What was checked and held

- **Text input.** Every place a person types is a native widget: `GtkEntry`, `GtkPasswordEntry`,
  `GtkTextView` (multiline fields and the note editor), and `GtkSearchEntry`. The input method's
  preedit is the widget's, and the window's key controller runs in the bubble phase, after the
  focused widget and its input method. Only Control+Tab is taken in the capture phase. `/MaxLen`
  counts characters on both control kinds and treats zero as a limit. The prefix-of-value
  behaviour is 2375-F03 and is not re-filed.
- **Reentrancy.** `with` drops a callback that arrives while the host is borrowed. The two signals
  GTK emits synchronously from the host's own calls (`search-mode-enabled`, the notebook's page
  switch) are deferred to the idle queue. `GtkPrintOperation::run`, which turns a nested loop, is
  started from an idle, so its callbacks find the host free. Write-backs into controls set
  `suppress` around the change.
- **The thread line.** Every wake from another thread (device, sound, pictures) crosses through
  `MainContext::invoke` to a function that finds its window in a thread-local. No `Rc` crosses,
  and gdk4-rs's `assert_initialized_main_thread!` guards texture construction. The accessibility
  bridge's D-Bus thread sets an atomic flag, which a local timer drains. The one gap is H08, at
  launch.
- **Scaling.** The page area follows `GdkSurface:scale` (the fractional scale), re-measures on its
  notify, and sizes the raster to the whole device pixels the area covers (ADR 2250). The media
  window does not (H11).
- **Markup.** Rich text builds Pango markup with the text escaped (`markup_escape_text`) and the
  family filtered to letters, digits, space, `-` and `_` (`viewer_host::popup::family`).
  `archiving.rs` escapes its one markup label. Every other label takes plain text.
- **The restriction levels.** The menu is built when it is opened, from `Restrictions::entries`,
  for every scope and operation and the machine's acts. An ask dialog's first focus is the
  "do not" button, and closing it without an answer declines. That is the level's own rule.
- **Launch.** The document opens and the device comes up before `Application::run`. The
  accessibility bridge starts after the first refresh, the restrictions menu when it is opened,
  thumbnails when their rows are bound, and the notices window on request. Nothing was found
  that page one waits for.

## Not read

`tree.rs` beyond its labels; `rich_text.rs`'s layout arithmetic; `stand_in.rs`'s placement; the
zoom probe and `observation.rs` (opt-in diagnostics, documented in `doc/running-the-viewer.md`);
`presentation.rs` beyond the full-screen notify; `viewer-qt`'s print path (H02 names it as
unchecked); and the test modules. No window was run, because the round builds nothing.

## Fix groups, in order

1. **G1, the print job says what happened**: H01, H02. One cell shared by the operation's
   closures. Small, and it closes the two cases where a person is told the opposite of what
   happened.
2. **G2, saying it in the window**: H03, H04, H05, H07, H12, H13. H03 and H07 are shapes viewer-host
   already has (`Refusals::Sent`, the portal's `told`). H04 needs one announcement function in
   viewer-accessibility.
3. **G3, document-chosen data at a hand-off**: H06, H11. One display function for a URI in a
   question (it also closes 2385-W07), and a bound on a document-sized window.
4. **G4, keys and controls**: H09, H10. Each is local to viewer-gtk, with its Qt twin noted.
5. **G5, the main-loop boundary**: H08. One line per wake.
