# 5334 — The confined window plays §13.3's sound through the in-process window's decision and player

Session 2641. Status: **accepted, built**. The ledger rows for §13.3 and §12.6.4.14 keep their status
(`implemented`) and gain the code and tests below. Code: `crates/viewer-gtk/src/confined/media.rs`,
`crates/viewer-gtk/src/confined.rs` (`Confining::media_files`, `sounds`, `portal_calls`, Escape,
`Command::PlaysHere` in the opening), `crates/viewer-gtk/src/confined/tabs.rs` (`hush_all_but`, the
close). Context: RFC 0015 sections 5 and 6, ADRs 3202, 3301, 3317, 3329, 3417, 3433, `doc/todo/15`'s
row 1, and CLAUDE.md's clause 13 entry.

## Context

The confined window named every media event as unserved ("a media clip (clause 13)"). The events
already crossed the wire (`viewer_confined::protocol::event`, `Event::Media` with its `SoundData`),
and the in-process window's decision (`viewer_host::handing_here`, `handing_without_helper`) and its
player (`viewer_host::sound::Sounds`: a thread, `pdf-media-worker` confined, and the `quorra-sound`
helper) are written against no window in particular. CLAUDE.md's clause 13 entry asks that audio and
video be decoded in a confined worker of their own, with the host given samples and frames and never
the document's bytes, at the reader's level.

## Decision

1. **The same decision and the same player.** `Event::Media` goes to `ConfinedWindow::media`, which
   decides at `Confining::media_files` (`--media-files=`, the in-process level) with the in-process
   functions and the same sentences. A sound the level lets through is played by a `Sounds` of this
   window's, whose first sound starts the player, the media worker and the helper. A clip that is not
   played here is handed through the desktop portal (`hand_over_media_to` with this window's
   `PortalCalls`, whose late failures are said at a look). `Ask` puts the in-process question in the
   in-process dialogue (`question_window`). `Event::OperateMedia` reaches `Sounds::operate`, or is
   said as the clause's "there is no effect".
2. **The worker's viewer is told who plays.** The opening sends `Command::PlaysHere` before
   `Command::Open`, from `Hearing::of_a_playing_window()`, so §13.2.2's viability is judged for this
   window's player. A restart sends it again.
3. **What this process is given.** It gets the clip the worker's viewer read out of the document, and
   the samples the media worker decoded. It never gets the document's bytes.
4. **Escape stops a sound first**, then the print job and then the worker, as in the in-process window.
   The title carries `Sounds::title`. One window plays one sound in place of whatever sounds: a
   sound started in one tab stops the others' (`Strip::hush_all_but`). Each tab still has its own
   player, which is a choice, because a tab's sounds then end with its close.
5. **Pictures are not shown here yet.** `Command::ShowsVideoHere` is never sent, so a clip with
   pictures is judged as it is for a window that shows none, and handed over at the level. §13.4's
   poster is still said unserved. Both are `doc/todo/15`'s next rows.

## Consequences

- Tests in `confined::tests::media`: a sound activated through the worker plays to the recording
  double, and Escape stops it and keeps the worker; a refusal is said and opens no device; a
  rendition is paused, resumed and stopped through the worker; a stop with nothing playing has no
  effect. Planted failures: `Event::Media` not acted on fails the first test at "said the sound was
  sounding"; Escape that aborts while a sound sounds fails it at "said the sound was stopped".
