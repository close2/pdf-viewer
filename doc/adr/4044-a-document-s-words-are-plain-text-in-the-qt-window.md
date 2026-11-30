# 4044 — A document's words are plain text in the Qt window

Session 2401. Status: **accepted**. Context: review 2392 finding Q02; ADR 4040 (the one escape for
a terminal and a title); `viewer_host::popup::thread_html` (the escaped rich reply thread).

A `QLabel` left at `Qt::AutoText`, and every tooltip, is read as HTML whenever
`Qt::mightBeRichText` guesses so from the text alone. The status line, a field's `/TU` tooltip, the
script dialogue (`app.alert`, `app.response`), the restriction question and the password prompt
were such labels, and each can quote the document: a `<!--` hid the rest of a refusal, and an
`<img>` had the unconfined process read a local file.

**Decision.** `window.cpp` has two helpers. `plainLabel(text, parent)` makes every label it shows,
set to `Qt::PlainText` before its text is set. `plainTip(text)` is every tooltip, as
`Qt::convertFromPlainText`'s rich text, which draws exactly the characters given, because a tooltip
has no format setting. The one exception is the popup's reply thread, which is rich text only where
`thread_html` escaped every character of the document's. It says so where it is made.

Where a sentence reaches a terminal or a title it goes through `viewer_host::untrusted::said`
first: `Host::say`'s `note:` line, the field and click notes on standard error, and `Host::title`.
The status line keeps the sentence as written, because a plain label draws control characters as
nothing worse than boxes.

**Evidence.** `window_checks` says `the field <b>x</b><!-- hidden --> has no control` and reads the
status line and its tooltip as a person sees them. Before the fix both were read as markup. A
census test (`every_label_and_tooltip_in_the_window_is_plain_text`) holds every `new QLabel` to
`plainLabel` or the thread and every `setToolTip` to `plainTip`. Main's `window.cpp` has 11 labels
and 4 tooltips outside that rule. A title test shows a `dc:title`'s U+202E written as its escape.
