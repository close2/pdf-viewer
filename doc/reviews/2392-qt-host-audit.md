# 2392 — The Qt host audited

A read-only audit of main at `7c762306c`. It built nothing and ran no gate. I worked in the
worktree `pdf-viewer-audit4`.

The question is what a reader gets from `quorra-qt` and what the C++ half of its boundary can do
wrong. The brief listed: whether every command the core offers can be reached from a menu or a key,
whether every core report is shown, the four restriction levels, text input, high-DPI scaling, the
C++/Rust boundary, the accessibility bridge, dropped files and launch eagerness. The evidence is
the code: `crates/viewer-qt` (its Rust side and `cpp/window.cpp`, `cpp/window.h`), the shared
`viewer-host` it builds on, and `viewer-gtk` where the two hosts are compared. Each finding names
the failing test a fix round writes first.

Already filed and not filed again here: 2342-H01 to H09 (hosts and the ABI; H02 is the status line
hidden by `/HideWindowUI`), 2364-D09 (unchecked `QImage` dimensions for miniatures and previews),
2372-R01 (one page size for a whole print job), 2325-Y01 to Y14 (the accessibility tree), 2316-R01
to R12 (restriction controls), and 2307-S01 (an unconfined parse).

The findings are in `doc/reviews/2392-qt-host-audit/findings.json`, ids `2392-Q01` to `2392-Q12`:
**12 findings: 2 high, 8 medium and 2 low.**

## The findings

| id | severity | one line |
|---|---|---|
| Q01 | high | The file-select chooser's lambda keeps a raw `QLineEdit*` across `QFileDialog::getOpenFileName`'s nested loop. A `/Dur` page turn or a script timer in that loop rebuilds the controls with `deleteLater`, and `entry->setText` then writes to freed memory. |
| Q02 | high | The status line, the controls' `/TU` tooltips, the script dialogue (`app.alert`, `app.response`) and the question and password prompts are `Qt::AutoText` labels fed document text. A document can write HTML into them that hides the rest of a refusal line or loads a local image. |
| Q03 | medium | A print job's per-page reports, including "page N did not print", go only to the status label. Each page's sentence replaces the last, "the print job was sent" replaces them all, and none of them reaches the terminal. |
| Q04 | medium | Both toolkit hosts rasterise printed pages on the GUI thread at printer resolution, with no `Interrupt`. This is the shape ADR 0668 removed from the screen. |
| Q05 | medium | The page reports the right and middle buttons as a primary press: a right-click follows a link or presses a button. Only Qt does this, and its own control path checks `LeftButton`. |
| Q06 | medium | Single-line and password controls count `/MaxLen` in UTF-16 units. The model and the multiline control count code points, and a cut surrogate becomes U+FFFD in the value. |
| Q07 | medium | `Command::NullFontSubstitute`, the reader setting A738 makes owed "in the host", is sent by no window. |
| Q08 | medium | `Edit::FreeText`, `SetFreeText`, `Attach` and `Detach` cannot be reached from the Qt window. Attach and Detach can be reached from no window at all. |
| Q09 | medium | Launch refusals (a reader-named directory's files, reference refusals) go only to the terminal, while the C window shows them. |
| Q10 | medium | About fifteen commands have one Latin-letter key and no menu entry. On a non-Latin layout an unmodified letter arrives as the layout's key, so none of them can be reached. |
| Q11 | low | The toolbar's accessible names are the glyphs `‹ › − +`. |
| Q12 | low | No window accepts a dropped file. |

**Memory safety at the boundary.** Q01 is the only path found to a use-after-free. The boundary is
otherwise careful. Every pixel crossing checks the buffer against `width × 4 × height`
(`append_frame`, the printed page), except the two 2364-D09 already holds. Every index the C++
sends is read with `get` on the Rust side. Rust calls no Qt object except `append_frame`, inside
`collect_frames`, on the GUI thread. The four background producers (drawing, accessibility, faces,
the presentation clock) are polled by `QTimer`s on the GUI thread. The rule that Qt objects are
touched only on the GUI thread holds.

**Lost reports.** Q03 and Q09 are sentences that reach nobody in a window started from a launcher.
Q02 is worse, because there the document chooses what is lost.

## The brief's list, item by item

- **Commands from menus and keys.** The shared table (`viewer_host::keys`) maps every
  `WindowAct`, and `Host::window_act` answers all twenty-six. A census of the core's `Command`
  variants against viewer-qt and viewer-host found two never sent: `View`, which is the confined
  worker's resume and not a reader's command, and `NullFontSubstitute` (Q07). It found edits
  that cannot be reached (Q08). The menu bar carries only the restriction headings (Q10).
- **Reports shown.** `NativeWindow::react` is exhaustive and shared. Refusals, warnings and
  reports go through `tell` to `Host::say` (status line and `note:` on standard output). The
  title carries ADR 1831's lane sentence through `title_notes`. Generated and declined XFA pages
  are page reports. The gaps are the C++ `say` (Q03), the launch (Q09) and the label format (Q02).
- **The four restriction levels.** Held. `restriction_menu` builds every scope, operation and
  level from `viewer_host::Restrictions::rows`, whose set does not depend on the policy, so
  choosing by index is sound.
- **Text input.** Fields, notes, the find bar and the dialogues are Qt widgets, so IME preedit,
  dead keys and compose are the toolkit's. `textEdited` is used where it must be (it does not
  fire for a preedit), and the page itself takes no text. The copy is `text/plain` alone, and
  the X11 primary selection is not set, which is a convention and not a finding. The MaxLen unit
  is Q06.
- **High-DPI.** Held. The device pixel ratio is applied once in each direction. The C++
  multiplies pointer and wheel positions by `devicePixelRatioF` and divides every placed rectangle
  by it, and the Rust side multiplies only a notch's distance (`scroll_by`, `scrolled`). Wayland's
  first guessed size is held until the configure (ADR 2267), and `DevicePixelRatioChange` is read
  from Qt 6.6.
- **Ownership.** `run_qt_host` makes `QApplication`, then `MainWindow` owns the `rust::Box<Host>`
  and drops it before the application ends. A Rust panic aborts at cxx's boundary.
- **Accessibility.** AccessKit is brought up after the first frame (`attend` from `painted`). The
  second application root on the bus is ADR 0623's recorded price. Q11 is the chrome.
- **Dropped files.** Q12.
- **Launch eagerness.** Held as far as was read. The document opens on the opening thread before
  `QApplication` exists. The accessibility bridge, machine faces, presentation clock and drawing
  look are created stopped. Not concluded: whether `build_panels`, which flattens every tab on
  `Event::Opened`, delays the first frame. It is 2309-P06's question asked of this host, and it
  needs a measurement this round could not take.

## What was read and not read

Read: `crates/viewer-qt/src/lib.rs`, `bridge.rs`'s declarations, `host.rs` (open, the
`NativeWindow` impl), `host/input.rs`, `host/react.rs`, `host/window.rs`, `host/printing.rs`,
`host/restrictions.rs`, `host/questions.rs` in part, `host/panels.rs`' `build_panels`, `access.rs`
in part, `keys.rs`' translation, `bin/quorra-qt.rs`' `main`. From `cpp/window.cpp`: the page
area's events, the constructor, `say`, the print dialogue, `keyPressEvent`, `eventFilter`,
`pointerThroughControl`, `applyUpdates` in part, `rebuildControls` in part, `append_frame` and
`showFrame`, the question, script and password dialogues, and `run_qt_host`. From `viewer-host`:
`keys.rs`' table, `native_window.rs`' `react` and the speaking methods, `native_window/launch.rs`,
`restriction.rs`' rows, `script_asks.rs`. ADRs 0623 and 2125, and 2612 in part.

Not read: `host/notes.rs`, `host/tabs.rs`, `host/pictures.rs`, `host/stand_in.rs`,
`host/archiving.rs`, `page.rs`, the rich-note layout in `window.cpp` (about 700 lines), the
scatter view, and the tests. Nothing was run on a display.

## Fix groups, in order

1. `qt-nested-loops-hold-no-raw-widget` (Q01)
2. `qt-document-text-is-plain` (Q02)
3. `qt-print-reports-are-said` (Q03)
4. `print-draws-off-the-toolkit-thread` (Q04)
5. `qt-pointer-primary-only` (Q05)
6. `qt-maxlen-in-code-points` (Q06)
7. `launch-refusals-reach-the-window` (Q09)
8. `reader-settings-reach-every-window` (Q07)
9. `qt-keys-under-any-layout` (Q10)
10. `qt-reaches-every-edit` (Q08)
11. `qt-chrome-named-for-assistive-technology` (Q11)
12. `windows-accept-a-dropped-file` (Q12)
