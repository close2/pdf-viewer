# Q2234 — May a document's `/HideMenubar` hide the command menus and leave the levels?

Asked by round 2733, which read the six `departed` rows of clause 12 again (ADR 6069). Nothing below
is built; meanwhile §12.2 stays `departed` as its note states.

Table 147: `/HideMenubar` is "[a] flag specifying whether to hide the interactive PDF processor's
menu bar when the document is active". `quorra-gtk` and `quorra-qt` do not obey it. ADR 1145 argued
that the only menu bar they had held the reader's restriction levels, and a document that hid it
would take away the control over itself (principle 3, *it shall always be possible to turn them
off*). That premise no longer holds: since ADR 4140, which answered review 2392's Q10, both bars
open with the key table's command menus and keep the levels after them.

The choices:

1. **Obey it for the command menus, keep the levels' menu**, and say so with the sentence the
   windows already say (`NOT_THE_DOCUMENTS_TO_HIDE`). The departure narrows to principle 3's part.
   Its cost: on a document asking, the commands are reached by key alone, which is what review
   2392 Q10 found most readers never do, and on a non-Latin layout not at all.
2. **Keep the departure whole**, on ADR 4140's reason as well as ADR 1145's.
3. **Make `/HideMenubar` a document restriction at the reader's four levels**, `warn` by default as
   A834 set `/Enforce`; the levels' menu stays at every level.

*Recommendation*: **1**. The table's flag is the producer's, principle 3 protects the levels and
not the command menus, and Table 29's full screen already hides every menu at a document's request.
