# 3984 — Every lane a window draws a page in is said

Session 2353. Status: **accepted**. Context: review 2338 findings V03 and V04, review 2342 finding
H01; ADRs 1831, 0376, 1466, 1962; `doc/questions/A393`.

## The decisions

- **V03: `quorra-confined` names a page the worker's window draws past `WARN`.** `pricing::Spoken`
  keeps each page the worker took the window route for, with the sentence from when it did
  (both predictions, and whether the window's is measured). One terminal line is printed when the
  route changes, `quorra`'s "note: the page was drawn on the processor, the faster of the two
  here", and the title names the first such page and how many more. A page given back to the
  device is forgotten. A route the worker refused is never named as the one that drew the page.
- **V04: a declined function shading is said on the terminal and in the title, in both windows.**
  `quorra-confined`'s render thread now carries `last_function_paints().refusals()` home as
  `quorra`'s does. In both windows a change in the set prints one line per ground and puts
  `viewer_host::status::function_shadings`' one-line note in the title. The trace keeps every frame's.
- **H01: a window with no device lane says so in the title.** `WindowState::title_notes` adds
  `NO_DEVICE_TITLE` where `lane` is `None`. That is every page of `Quorra.App` and of
  `quorra_window`'s callers, and of Qt and GTK under `--cpu`, where the sentence is just as true.
  When RFC 0010's N3b gives the Windows window a lane, the lane's own sentence replaces it.

## Cost

Two more title notes, each said only while it holds.
