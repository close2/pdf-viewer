# 5357 — The confined window shows a clip's pictures and §13.4's poster through the in-process window's functions

Session 2644. Status: **accepted, built**. The ledger row for §13.4 keeps its status (`implemented`)
and gains the code and tests below. Code: `crates/viewer-gtk/src/host/pictures.rs`
and `crates/viewer-gtk/src/host/media_window.rs` (the `ShowsPictures` trait), `crates/viewer-gtk/src/confined/media.rs`,
`crates/viewer-gtk/src/confined/heard.rs` (`Query::Screen`), `crates/viewer-gtk/src/confined/courier.rs`
(`Batch::screens`), `crates/viewer-gtk/src/confined.rs`. Context: RFC 0015 section 6, ADRs 3538, 3545,
3555, 3587, 3595, 3609, 3610, 3901, 5069, 5334, `doc/todo/15`'s rows 1 and 2, and CLAUDE.md's clause 13
entry.

## Context

ADR 5334 brought §13.3's sound to the confined window and left a clip's pictures and §13.4's poster
out: `Command::ShowsVideoHere` was never sent, so a clip with pictures was handed to this machine's
player, and `Event::Poster` was said unserved. Everything the pictures need already crossed the wire:
`Event::Media` with the clip the worker's viewer read out of the document, `Event::Poster` with the
movie file, `Command::ShowsVideoHere`, `Command::OpensMediaWindows` and `Query::Screen`. The player,
`viewer_host::video::Pictures`, decodes in `pdf-media-worker`'s confinement and is written against no
window. What was written against one window was the GTK code that holds the pictures up:
`host/pictures.rs` and `host/media_window.rs` were `impl Host` blocks reading the in-process viewer.

## Decision

1. **The same functions, over a trait.** `crate::host::pictures::ShowsPictures` is what a window lends
   them: its `Pictures`, the widgets held up (`HeldUp`), the document in front, the rectangle of an
   annotation, the page layer and its scale, the toplevel, a sentence said and a command told. The
   picture, the controller bar, the posters, the look timer, Escape, Space, the bar's press, the
   wheel over an overflowing picture and the floating or full-screen media window are its default
   methods and generic functions, and both `Host` and `ConfinedWindow` implement it. The wake of the
   decoding thread holds one call per window, so it serves any window type.
2. **The rectangle crosses with the frame.** The in-process window asks its viewer `Query::Screen` at
   each placement. The confined window cannot ask on GTK's thread (ADR 5005). So each batch names the
   annotations a picture or a poster is held up over (`Batch::screens`). The courier asks
   `Query::Screen` of each after the commands, in the same exchange as the frame, and `Heard` answers
   only those, as it answers the pointer's questions only at the point asked (ADR 5101). The picture
   is held up again after every exchange, over the frame it came with, so the picture and the page
   move together. A clip or poster that starts asks for an exchange with no command (`reask`), which
   places it. **A poster is decoded after the exchange its event came in**, on the media worker's
   thread, so the batch sent at the event cannot name it yet. After each look at the player, the
   window compares the annotations held up with the ones the last batch asked about
   (`ShowsPictures::looked`), and asks again where they differ. Without this, the poster waited for
   the reader's next command; one run of the test under `cargo test` showed that.
3. **The window is judged as the in-process GTK window is.** Its hearing is
   `Hearing::of_a_window_opening_windows(SCREENS)`, and the opening sends `ShowsVideoHere` and
   `OpensMediaWindows` from it after `PlaysHere`. A restart sends them again.
4. **Keys and the pointer as in process.** Escape stops a clip's pictures with its sound before it
   ends the worker. Space resumes a clip held or paused before it turns the page. A press on the bar
   is the bar's, the wheel over a `/F 3` picture that overflows is the picture's, and a synchronous
   movie or sound holds every key but Escape and the pointer with the in-process sentences. A tab's
   close ends its clips.
5. **What this process is given.** The clip and the movie file the worker's viewer read out of the
   document, and the pictures the media worker decoded. It never gets the document's bytes.

## Consequences

- Tests in `confined::tests::pictures`: a clip activated through the worker shows its own pictures
  in order over the rectangle the worker answered, and Escape takes them down and keeps the worker;
  a poster is held up until the movie plays in its place, and a press on the bar pauses it.
  Planted failure: `Batch::screens` left empty fails both, at "held up the clip's last picture" and
  "held up the poster", since no exchange says where the rectangle is.
- A picture is placed one exchange after its clip starts, which is the latency of any answer in this
  window (ADR 5069).
- `doc/todo/15`'s rows 1 and 2 are done. What stays in process is row 3: scripts, the archival
  conversion and a copy encrypted afresh.
