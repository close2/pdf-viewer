# 4043 — A nested loop holds no raw widget

Session 2401. Status: **accepted**. Context: review 2392 finding Q01; ADR 3041 (the file-select
field's typed path).

`QFileDialog::getOpenFileName` runs an event loop of its own, and the Qt window's four timers
(drawing, accessibility, faces, the presentation clock) run inside it, because they are guarded
only by `busy_`. A `/Dur` page turn or a script's timer there changes the placed fields, and
`rebuildControls` deletes every control with `deleteLater` — which the dialogue's loop carries out.
The chooser's lambda held the field's `QLineEdit` as a raw pointer and wrote the chosen path
through it after the dialogue returned: a write to freed memory in the unconfined process.

**Decision.** The chooser is `MainWindow::chooseFileInto(QPointer<QLineEdit>)`. A `QPointer` is
cleared when its widget is destroyed, and the function writes nothing when it is null. A field that
survived the dialogue was not rebuilt, since a rebuild deletes every control, so the index its
`textEdited` connection carries still names the same control. The rule for this file: a widget
pointer that lives across any nested loop (`exec`, a static dialogue) is a `QPointer`.

**Evidence.** `window_checks` (offscreen) opens the chooser, has the field's `deleteLater` run inside
the dialogue's loop, then answers the dialogue with a file. With the raw pointer the test process
died of `SIGSEGV`; with the `QPointer` nothing is written and the check passes.
