# 2473 — The toolkit windows audited since the last audits

This is a read-only audit of main at `433a265bb`. It built nothing and ran no gate. I worked in the
worktree `pdf-viewer-audit`.

The question is what changed in `viewer-ui` (`quorra` and `quorra-confined`), `viewer-qt` and
`viewer-gtk` since `a9e3fe024`: about 4,000 added lines over 25 commits, outside fixtures and
tests. The main subjects are:

- 2392's and 2393's fixes: printed pages drawn off the toolkit's thread (ADR 4127), a launch's
  refusals said in the window (ADR 4129), the command menus (ADRs 4140, 4141), named tool buttons
  (ADR 4142), the file commands and the free text drag (ADRs 4147, 4148) and the dropped file
  (ADR 4149);
- the preferences dialogue (ADR 4191);
- the revocation fetch and save keys (ADR 4216);
- the fresh copy chooser (ADR 4220);
- the next page read ahead in every window and in the confined worker (ADRs 4227, 4243 to 4245);
- the confined window's owed saves and escaped sentences (ADRs 4039, 4040), and its open cut toward
  its bands (ADRs 4270, 4271).

The code was read as a reader using each window and as the maintainer of a host. In order, the
priorities were: a report a window drops, work added before page one, and a window that acts on
the wrong document.

To avoid filing anything twice, I checked the findings of reviews 2307 to 2398 and 2466 to 2472
that name these crates, 2470's whole list above all. Several candidates were already filed and are
left out:

- 2470-V05: the core makes the fresh copy for whichever document is focused.
- 2470-V13: a panicked read ahead is said only to the trace. `quorra`'s own `read_ahead_while_idle`
  has the same shape.
- 2470-V15: a dropped file's name must be UTF-8.
- 2466-B01 and B03: the confined read ahead's face requests, and the confined window's unescaped
  terminal sentences.
- 2394-U08 and U09: the confined window's own key table, and its gaps.

W02 and W03 name where a window makes 2470-V05 worse. They do not restate it.

The findings are in `doc/reviews/2473-toolkit-windows-since-the-last-audits-audit/findings.json`,
ids `2473-W01` to `2473-W10`: **10 findings: 1 high, 2 medium and 7 low.**

## The findings

| id | severity | one line |
|---|---|---|
| W01 | high | GTK holds keys and menus while a printed page draws. It does not hold a press, a tab, a drop or an arrival, so the focus can move mid-job. The printed document then stays in print intent and the rest of the job prints blank. |
| W02 | medium | The free text editor and the fresh copy chooser answer into whichever document is focused when they are accepted, arrivals keep opening under them, and the chooser names no file (`<name>`). |
| W03 | medium | `quorra` and `quorra-confined` print the fresh copy offer to the terminal and offer no copy. `quorra` has a question card (ADR 4220's premise does not hold for it). |
| W04 | low | `quorra` still cannot attach or remove a file. 2392-Q08's fix stopped at the toolkit windows, and nothing says so. |
| W05 | low | `quorra-confined` ignores a dropped file without a word. |
| W06 | low | GTK builds the whole command menu before page one, and Qt builds it on first open. The difference is not measured. |
| W07 | low | GTK's free text editor and remove-a-file list have no accessible name. |
| W08 | low | Qt's "page N did not print" loses the reason GTK states. |
| W09 | low | Qt loses a file dropped while the window is busy, without a word. |
| W10 | low | The confined-against-in-process instrument holds the device, and with it the card's lock, through its sleeps and polls. |

## What held

- **Reports.** Both toolkit windows now start their launch with `Refusals::Held`, and say at the
  join what a named directory refused. Qt's `say` reaches the terminal escaped. Every new
  `Event` (`FreshCopyOffered`, `FreshCopy`) has an arm in all four windows. The print jobs' last
  words name every page that did not print. W08 is the one exception.
- **Launch path.** Read ahead is asked only after every page on the screen has been presented
  (`Viewer::read_ahead`'s first condition), in all four windows. Its threads never touch the
  device. `quorra-confined`'s `anticipate` reads page one's interpretation and nothing beyond it
  (ADR 4271). Qt builds its command menus on `aboutToShow`.
- **The GPU lock.** No window's device code changed apart from GTK's wake, which now queues on the
  main context with `idle_add_full` rather than `invoke` (ADR 4096). The read ahead and print
  threads draw on the processor. W10 concerns an instrument, not a window.
- **Threads.** GTK's wakes from the decoding, playing and drawing threads now reach the
  thread-local window list on GTK's own thread. The Qt print loop holds `busy_` across its
  `processEvents`, and `arrive()` puts itself back in line rather than open under it.
- **The confined window.** A worker's `Saved` is written only while a save is owed, the count
  resets when a worker is restarted, and an unasked `FreshCopy` is refused by name.
- **Revocation.** The questions carry their `DocumentId` in `quorra` (`Pending::Revocation`) and
  in the shared trait (`Asked::Revocation`).

## Fix groups, in order

1. **Toolkit print hold** (W01, W08, W09). Hold GTK's pointer, header buttons, tab strip, drop and
   arrivals while `print_sheet` stands, as Qt's `busy_` does. Better: make the job carry its
   `DocumentId` so `Finish` cannot land elsewhere. This is a core change beside 2470-V05.
2. **Questions name their document** (W02, W03). Keep the free text editor's and the chooser's
   `DocumentId`, refuse an answer whose document is no longer in front, put the file's name into
   `fresh_copy_question`, and give `quorra` the chooser on its question card.
3. **Window parity** (W04, W05, W07).
4. **Launch path** (W06, W10), measurement first.

No owner question is needed. Each fix follows from a rule CLAUDE.md or an ADR already states.
