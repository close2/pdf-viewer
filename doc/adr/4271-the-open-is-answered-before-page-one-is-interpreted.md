# 4271 — The confined open is answered before page one is interpreted

Session 2458. Status: **implemented**. Context: ADR 4256 (`bug1815476.pdf`'s open 40 ms over the
in-process window's 1.8 ms), ADR 1539 (an open is followed by page one's interpretation, viewport or
not), ADR 1531 (the launch path's second overlap), ADR 4244 (a frame kind that is a core method's).
It cites no clause and moves no ledger row.

## Context

The worker interpreted page one inside `Command::Open`'s answer (`Viewer::anticipate`), so that a
host opening before its window exists would find the page read by its first `Resize`. That held the
open's answer — the page count, the title, everything the open says — for as long as page one takes.
`tests/launch_path.rs` times the in-process open before `anticipate`, and `quorra` calls
`anticipate` itself on its opening thread; the confined open carried the page inside its own figure.
`bug1815476.pdf`'s page one is the heaviest of the launch gate's documents, and that is the 40 ms:
the cost is ours, it is page one's interpretation, and it was on the wrong side of the answer.
Its `first_page_ms` boundary was +8.4 ms, the fixed part every document shows.

## Decision

**Page one's interpretation is an exchange of its own, `FRAME_ANTICIPATE` (9)**, which a host asks
for after its open while its device comes up — `Confined::anticipate`, `Viewer::anticipate` across
the boundary, answered by an events frame with what the interpretation said. The greeting moves to
`PDFVCF20`. `quorra-confined` asks for it on its opening thread, after the open, as `quorra` does;
a host that never asks loses only the overlap, and the first `Resize` reads the page. The thread
that reads the rest of the document starts after the anticipation, or at the first other frame.

**Not after the open's answer, unasked**, which was the first construction and failed on the very
document that motivated it: the worker decodes `bug1815476.pdf`'s CCITT images through its host,
and a request made outside an exchange read the host's next frame as its answer. The worker died
on the first resize ("a frame whose kind or length this build does not define") in every run of
the A/B, while every test in the crate passed. Whatever the worker does that may ask the host
anything belongs inside an exchange the host is waiting on.

## Consequences

- `tests/confined.rs`: `an_open_before_the_viewport_answers_before_page_one_is_interpreted` (a page
  that never finishes, behind no viewport: the open is answered), `an_anticipation_after_the_open_
  reads_page_one_for_the_first_viewport`, and `a_page_one_that_asks_its_host_is_anticipated_inside_
  an_exchange`, which fails with the unasked construction planted back.
- The time to the first page is not shortened: the interpretation moves from the open's answer to an
  exchange of its own beside the device's bring-up. What moves is when a host knows what it opened.
