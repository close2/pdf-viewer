# 2375 — Form interaction audited: focus, tab order, keystrokes, commit and undo

Round 2375 was read-only, on main at `82fb721b5`, and worked in the worktree `pdf-viewer-audit6`.
No `cargo` command ran (brief section 1). The findings are in
[`2375-form-interaction-audit/findings.json`](2375-form-interaction-audit/findings.json), in 2370's
schema: 2038's, with a severity, a failing test and a fix group added. Each finding gives its file
and line, the clause, the evidence, the failing test a fix round writes first, and the fix group.

The question was what happens to a value a person types, picks or toggles: whether it is lost,
changed, or committed at the wrong time. Every finding is about that path.

## What was audited

- **Tab order.** `pdf_model::tab_order` (all five `/Tabs` values, the default, rotation,
  `/Direction`, `step`) and `viewer_core`'s `move_focus`, `focus_on`, and the page turn's blur
  (`navigation.rs` `page_events`).
- **Event order.** `Viewer::raise` and the press's `Down`/`Blur`/`Focus` ordering in `pointer.rs`,
  `commit_typed`, `form_selection` and `cancel_field`.
- **The value path.** `ViewState::set_field` with `admitted`, the keystroke and selection
  verdicts, `accepted` (DoNotScroll), `held_to_max_len` (MaxLen and Comb), the read-only filter,
  `reset_form` and `forget_statements`, a script's `apply_edits`, and the calculation write.
- **The log.** `Open::commit`, `commit_field`, `abandon_field`, `replay`, `dirty`, and
  `move_cursor`.
- **Save.** `Viewer::save`, `before_save` and `written_with_scripts`.
- **Hosts.** `viewer_host`'s `toggling`, `pressed`, `decide` and `TypedPaths`. `quorra`'s
  (`viewer-ui`) `typing` modules: `keys`, `aiming`, `choices` and `clipboard`, plus `wheel` and
  the key dispatch in `window.rs`. The GTK, Qt and FFI hosts were checked only for whether they
  read `CommitOnSelChange` and `NoToggleToOff`.
- **Clauses read in `doc/md/`.** §12.5.1's `/Tabs` list; Table 197 (`/E` to `/Bl`); Table 199;
  Tables 229, 231, 232 and 233 (each flag the brief names); and the bit-27 row in full.

## What holds

- **All five `/Tabs` orders** are implemented as §12.5.1 states them. Geometry is taken after
  `/Rotate`. `/Direction` orders rows and columns. `W` is the widgets in array order, followed by
  the other annotations in row order. For `S`, annotations outside the tree follow in array order,
  which is the processor's choice the clause leaves open. A page with no `/Tabs` uses `A`, and the
  module says that is a choice.
- **Focus moves raise their events in Table 197's order**, and the field is committed at `/Bl`
  before the widget's own action and before a hybrid form's `exit`, which is ADR 1592's order. A
  page turn blurs and commits before the page's `/C`. Escape abandons the typing and logs the
  abandon, so a replay does not bring it back.
- **The flags**: Password values are withheld from the save and the person is told. Multiline
  decides whether Enter commits or inserts a newline. Combo `Edit` clear refuses typing in both
  the click path and the tab path. `NoToggleToOff` and `ReadOnly` are applied in the one shared
  host function. `Required` is reported at export, which is where Table 227 places it.
- **A script cannot overwrite** a field a person is typing into, and it says so (but see F06).

## Findings

| id | severity | finding |
|---|---|---|
| F01 | high | `quorra` addresses the field being typed into by a screen point, so after a scroll, a zoom or a PageDown the next keystrokes go into whichever field is under that point now. That field is never committed. |
| F02 | high | Undo replays only the person's log. A reset, an import, or a button's script write is erased by an undo of an unrelated edit, or a reset is silently reversed. None of them marks the document unsaved. |
| F03 | high | `/MaxLen`, Comb and DoNotScroll keep a prefix of the whole new value, so a character inserted into a full field deletes the field's last characters. |
| F04 | high | From the keyboard only a push button can be operated. Space on a focused check box turns the page. Radio buttons and choice fields have no keys at all. |
| F05 | medium | Save (and print) write a field's uncommitted typing, with no keystroke commit, validate, calculation or format run on it. |
| F06 | medium | An undo after leaving a field leaves that field "being typed into" with no focus. Its format is gone and every script write to it is refused. |
| F07 | medium | `quorra` ignores `CommitOnSelChange`. A pick commits only when the field is left. |
| F08 | medium | In `quorra`, an arrow key on a multiple-selection list replaces the whole selection with one item. |
| F09 | medium | A press on another widget performs its `/D` before the field it leaves is committed. |
| F10 | medium | In `quorra`, Tab out of a file-select field commits the pathname without reading the file. |
| F11 | low | A closed popup is a tab stop. |
| F12 | low | Tab wraps within the page, so a multi-page form cannot be filled by Tab alone. The cost of that choice is not written down. |
| F13 | low | `quorra` does not type into a password field at all (ADR 0247), because of its read-back design. |
| F14 | low | `NoToggleToOff` is enforced only in the hosts. The model accepts `Off` for such a radio set. |

## Fix groups, in the order to take them

1. **G1-log-coherence** (F02, F06): make every value-changing outcome a log entry, clear
   `reset` and `imported` at the start of a replay, and undo a field's typing together with its
   commit as one step. F02 is the one finding here that loses a value without any input from the
   person after the fact.
2. **G2-typing-identity** (F01): aim the keyboard at a field name and widget, not a point.
   Commit and drop the aim when the page turns or the widget leaves the screen.
3. **G3-length-limits** (F03): judge MaxLen and DoNotScroll against the inserted run. The same
   splice is what 2336-S03's `event.change` needs, so the two fixes share their data.
4. **G4-commit-timing** (F05, F07, F09, F10): commit before save and print, honour bit 27, blur
   before `/D`, and read a chosen file on every way out of the field.
5. **G5-keyboard-controls** (F04, F08, F13, F14): Space, arrows and Enter for buttons and
   lists, a list cursor apart from the selection, a password buffer, and `NoToggleToOff` in the
   model.
6. **G6-tab-walk** (F11, F12): popups out of the walk, and an ADR on crossing pages.

## Not filed, and why

- 2148-B03, B04 (`RadiosInUnison` and the second same-named button), 2148-B05 and B07, 2336-S01
  to S07 (keystroke `event.change`, calculation timing, `/CO`), 2325-Y04 and Y10 (republishing and
  read-only state for accessibility) and 2343-C03 to C06 (export round trips) cover the rest of
  this ground and are not filed again. 2325-Y04 says that Space on a focused check box dispatches
  `Command::Activate`. In this tree it does not, which is F04.
- **A1156** (field `ReadOnly` under the four levels) is answered and owed. Today the refusal is
  hard-coded in `ViewState::set_field` (`view/fields.rs:321-337`) and in `viewer_host::toggling`
  and `pressed`. Those are the sites the build changes. They are not a finding, because the
  answer's Owes line already carries them.
- DoNotSpellCheck: no host spell-checks, so the flag has nothing to suppress.

## What was not read

The GTK and Qt hosts' own entry, list and focus handling beyond the two flags, the
`quorra-confined` typing path (its own `typing.rs`, so whether F07 and F10 reach it is open), the WinUI host, and the XFA event paths beyond their place in `raise`. Rich-text
typing (a writer of `/RV` exists in `view/writing.rs`; editing it was not audited).
