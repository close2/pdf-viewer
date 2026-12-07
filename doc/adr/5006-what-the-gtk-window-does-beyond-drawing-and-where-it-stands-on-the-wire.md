# 5006 — What the GTK window does beyond drawing, and where each stands on the wire

Session 2600. Status: **accepted**. ADR 5005; `doc/todo/15`, `doc/ui-boundary.md`.

## Context

ADR 5005 puts the GTK window's pages on the confined boundary behind `--confined`. The brief asks for
every other thing the window does to be listed: which crosses the wire already, which needs a
message, and what stays in process by name.

## Decision

The list, read from `viewer_confined::Reply` and `wire::command` against `viewer-gtk`'s modules:

| what the window does | on the wire today | what the confined GTK window still owes |
|---|---|---|
| selection, copy | `Command::Select`, `Copy`; `Reply::Selected`, `LogicalSelection`; `Event::Copied` | the chrome layer and the clipboard on this side |
| find | `Command::Find`; `Reply::Found`, `Highlighted`; `Event::Searched` | the search bar wired to the courier |
| form fields | `CommitField`, `SetField`, `Focused`; `Reply::Field`, `Caret`, `FieldSelection`, `Fields` | `controls`' widgets placed from `Reply::Fields` rather than the in-process view |
| annotations, popups | `Markup`, `FreeText`, `SetNoteText`; `Reply::Popups`, `FreeText` | the note editor on the reply rather than the document |
| panels (outline, layers, attachments, thumbnails, properties) | `Reply::Outline`, `Layers`, `Attachments`, `Thumbnail`, `Properties` | `panels` answered by the courier |
| accessibility | `Reply::Accessibility` (`Structured`) | `viewer_accessibility::Bridge` fed from the reply, not from `pdf_model` in process |
| print | `Command::Print`; `Reply::PrintSize`, `PrintPage`; `Event::Printing` | `printing`'s sheets drawn from the reply |
| links | `Reply::Link`, `OverText`; `Event::OpenUri` | the pointer and the asking card of `viewer_host::policy` |
| §7.6.4.1's prompt | `Command::Open { password }`; `Event::PasswordRequired` | the card; until then the window stops by name |
| tabs, a second document | one `DocumentId` per worker | a worker per tab, or several documents per worker |
| media, scripts, archive, save | events cross; `quorra-confined` serves each | each of `quorra-confined`'s modules in GTK |

Every row but the tabs has its messages on the wire already, as far as this reading of `Reply` and `Command` goes; the tabs row needs a decision rather than a message. What each needs is the GTK host's side moved off
`WindowState::viewer`: the `NativeWindow` trait reads the in-process viewer directly, and is shared
with the Qt and C windows, so the move is a viewer-behind-a-pipe in `viewer-host` that all three take,
not a second copy of each module in this crate. Until that lands, these stay in process **by name** in
`doc/todo/15`, and the confined window names each one the document asks for.

## Consequences

`doc/todo/15` carries the table's third column as the remaining order.
