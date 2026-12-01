# 4129 — A launch's refusals are said in the toolkit window

Session 2423. Status: **accepted**. Context: review 2392 finding Q09; trap 5; ADRs 1580 and 2172
(the launch, written once).

The Qt and GTK hosts started `Launch` with `Refusals::Terminal`. Every refusal the opening thread
found went only to standard output: a file in a directory the reader named for anchors, trusted
lists, references or a recipient that did not take. A reader who started the window from a
desktop launcher never learned that the anchors they named were not read. The signature verdicts
that followed then looked like the document's fault.

**Decision.** `Refusals::Terminal` is replaced by `Refusals::Held`. `Launch::start` turns it into
a channel and the window's state keeps the receiving end (`WindowState::refused`).
`NativeWindow::take_the_opening` says each refusal through the window's `say` once the thread is
joined, so it reaches both the status line and the terminal. It says them after the open's own
sentences, so a window with one status line ends its open on the refusal rather than on a sentence
about the page layout. The thread-panicked path says them too. The C window keeps `Refusals::Sent`
and its own earlier look.

**Evidence.** `launch_refusals::a_named_directorys_refusal_is_said_in_the_window` opens the
committed document with an anchors directory that holds a file that is not DER. Before the fix the
status line read "this document opens in the OneColumn page layout (§7.7.2)". Now it names the file.
