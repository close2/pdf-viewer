# 5103 — The confined window asks for the password and follows the fragment

Session 2612. Status: **accepted**. ADRs 0718, 1332, 1967, 0209, 5005, 5101; `doc/todo/15`'s list.

## Context

`quorra-gtk --confined` stopped by name on an encrypted document and said on standard error that it
did not follow Annex O's fragment. `quorra-confined` already answers both (ADR 0718: the password
crosses into the confinement inside `Command::Open`), and the in-process GTK window puts §7.6.4.1's
prompt through `viewer_host::password`'s wording and counter.

## Decision

- **The prompt is the GTK window's own.** Its dialogue is now `host::password_window`, a free
  function over a parent window, the document's name, the attempt and an answer of
  `Option<Secret>`; `Host::ask_for_a_password` calls it, and so does the confined window on
  `Event::PasswordRequired`. The attempts are `viewer_host::password::Asking`'s; `Event::Opened`
  resets them; their end says `EXHAUSTED` and leaves the window open, the rule every window keeps.
- **The password crosses inside `Command::Open`, to the same worker**: the window sends the open
  again with it, as `quorra-confined` does; a decline says `CANCELLED`. The window reads the file's
  bytes again for the worker and parses nothing.
- **The password is kept for a restart**, in `viewer_host::password::Kept`: a worker replaced after
  a breach (ADR 0734) must open the document again, and asking the reader again for a page's breach
  would be the window's fault said as the document's. It is the second use ADR 1967's `Kept` names
  — an operation that opens the file again — and it is forgotten on a decline.
- **The fragment is `Confining::fragment`**, the text after `#` exactly as written (ADR 0209), given
  to the first open and the password's open, and not to a restart, which goes back to the reader's
  view instead.

## Consequences

A second document on the command line is still said and not opened: the confined window holds one
document, and a second needs the tabs `doc/todo/15`'s later rows bring.
