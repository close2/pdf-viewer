# 4351 — A print job holds every input that could change what it prints

Session 2508. Status: **accepted**. Context: review 2473 finding W01; ADR 4127 (a printed page
draws off the toolkit's thread); ADR 3343 (a synchronous sound holds the reader); ISO 32000-2
§8.11.4.5 and §12.6.3 Table 200's `/DP`.

Since ADR 4127 the GTK window turns its loop while a printed page draws, and
`gtk_print_operation_run` turns a loop of its own besides. The window held only a key and a menu
entry, and only while a page was drawing. A press on the page, a tool button, a tab chosen, a
dropped file and a document arriving from the command line all reached the core. `Printing::Finish`
and `Query::PrintPage` act on the document in front, and an open focuses what it opens. So a drop
mid-job printed the remaining pages blank, and the printed document kept its print intent for the
rest of its life: §8.11.4.5's "then all groups shall revert to their prior states" never happened.

**Decision.** The GTK host holds a print job from the grant that opens its dialogue to the
`Printing::Finish` that ends it (`Host::print_job`, set by `begin_the_print_job`, cleared by
`end_the_print_job`). `Host::holding` answers the print job first and then
`viewer_host::WindowState::held`'s sound and movie, and every input asks it: a key (Escape still stops a
drawing page), a menu entry, the wheel, the pointer, a tool button (`press_a_tool`) and a tab chosen,
which puts the strip back on the printed document. A dropped or chosen file, and one arriving from
the command line, waits in `Arrivals` (`open_the_next_when_free`); the job's end opens it. Each
held input is said in the status line.

**Why hold rather than snapshot.** A snapshot of what prints would have to be the whole view state
of one document, taken out of a core that keeps one focus; the hold is the shape ADR 3343 already
gave a synchronous sound, and the Qt window already holds the same inputs with its window-modal
progress dialogue (ADR 4127).

**Not held.** The script timers' ticks run in `viewer_host`'s shared presentation pump and are not
an input; a timer that edits a field between two printed pages is still possible, and is left in
the round's record.

**Evidence.** `host::chrome_tests::a_print_job_holds_a_drop_a_press_and_a_tool_button_until_it_ends`:
on main the dropped file opened mid-job (two documents); now the drop, a press and the tool
buttons are said as held, the job's end leaves `Query::PrintPage` unanswered for the printed
document, and the dropped file then opens.

**Cost.** One flag and one question per input. A person cannot read another tab while a job prints.
GTK's own dialogue blocks that while it is up anyway, so the hold only adds the time the pages draw.
