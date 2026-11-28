# 3919 — At script level `off` the merge keeps the template's `presence`, and counts what did not run

Session 2304. Status: **accepted** and built in `crates/pdf-model/src/xfa/merge.rs`.
Context: `doc/todo/78` section 5 (the first requirement, A840 item 2), ADR 3917 (the merge),
ADR 1932 (the window says once that a form is XFA), `CLAUDE.md`'s JavaScript exclusion (`off` by
default).

## The question

Of the 56 `/NeedsRendering` resources `doc/todo/78` read, 38 set a container's `presence` from a
script. DHL's shipment form starts with a `CustomerConfig` subform that its `initialize` hides.
The first requirement says what page one shows at the reader's default level, `off`. It is laid out
from the template and the data alone, and a `presence` a script would set stays the template's.

## How the merge reads such a template

- **The merge holds no script engine and takes no level.** It is chapter 4's steps 1 to 3
  (page 181). Page 388 places `initialize` after them, and `calculate`, `validate` and the Form
  DOM's `ready` follow. So the Form DOM is the same at every level. What a level changes is
  whether those events run *on* it afterwards, and that belongs to the object model `doc/todo/78`
  section 4 prices as the third piece.
- **`presence` is read from the template and decides nothing here.** Page 68 says it leaves data
  binding alone. A hidden subform binds its data like a visible one, so a later script that
  reveals it finds its data already bound. Each form node carries its template's value (`visible`, `hidden`, `invisible`, `inactive`; page 841's grammar). The test
  `presence_is_the_templates_and_initializers_do_not_run` merges a subform whose `initialize` sets
  `presence = "hidden"`, and its node stays `visible`.
- **What did not run is counted, not lost.** `FormDom::unrun_initializers` counts the instances
  whose template states an `initialize` event. That count is the fact behind the sentence that
  the first requirement puts on the window, that the form's scripts did not run and the page may
  differ from what its producer intended. The sentence is said where the generated page is shown,
  so it is written with the page view piece (`doc/todo/78` section 4's seventh row). Nothing shows
  a generated page yet, and ADR 1932's sentence still stands for every `/NeedsRendering`
  document.

## What it costs

A form whose producer hid a subform in `initialize` shows that subform at `off`. The first
requirement accepts this: "A dynamic form's layout is never held back until the reader raises the
level". The window says so, and the reader can raise the level. A `presence` set by a script is not
a value the merge could find in the file without running the script, and running it at `off` is
exactly what the level forbids.
