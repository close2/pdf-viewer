# 3981 — A document cannot hide the reader's warnings

Session 2353. Status: **accepted**. Context: review 2342 finding H02; `CLAUDE.md` principle 3 (a
document's restrictions are the reader's to set); ISO 32000-2 §12.2 Table 147 `/HideWindowUI`,
§7.7.2 Table 29 `FullScreen`.

## The decision

Every sentence a window says goes to its status line, and `/HideWindowUI` or full screen hides
that line in all three hosts. A refusal, a restriction's `warn` sentence or a repair note said
then reached only a terminal, and on Windows, where `Quorra.App` has no console, nothing. A
document asking for its furniture hidden was asking for every warning about itself to go unseen:
`warn` became `off`.

Of the three constructions the review offered (a transient overlay, a title note, the preference
declined for that warning), **the preference is declined for that sentence**. `Presenting::heard`
records that such a sentence was said; `Presenting::chrome` then shows the status line whatever
Table 147 or Table 29 hid; `NativeWindow::tell` calls it, applies the chrome again where it changed,
and says the sentence. The line stays until the reader next enters or leaves full screen, which is
the reader's own act on the window's furniture. Only the status line comes back; the tool bar, the
panels and full screen itself are left as the document and the reader set them.

`tell` is used for `Event::Refused`, `Event::Warned` and `Event::Reported`, a media clip refused or
played without asking, a link said, and the refusals of a submission, a fetch, a policy or trusted
list fetch, a remote document, an unpacking and a launched file. An `ask` outside full screen is a
modal question, which no chrome flag hides. In full screen it is held until the presentation ends
(ADR 2309), and the sentence that says it waits is told the same way, so the reader knows a
question is waiting.

**Why not the others.** An overlay is a drawing in three toolkits and on the C ABI, with a timer
each, for a sentence the status line already carries. A title note does not survive full screen,
which has no title bar.

## Cost

A document that hides its window furniture and also draws a repair note gets a status line it
asked not to have. That is the price of the reader seeing what the reader's level said. The
decision is made once, in `viewer-host`, so the three hosts change no code.
