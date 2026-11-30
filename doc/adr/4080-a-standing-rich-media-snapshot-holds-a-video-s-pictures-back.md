# 4080 — A standing rich media snapshot holds a video's pictures back

Session 2411. Status: **accepted and built**. Code: `viewer-core`'s `Associated::snapshot`
(`interact/rich_media.rs`'s `played`); `viewer-confined`'s rendition record; `viewer-host`'s
`video.rs` (`Shown::snapshot`, `VideoPlayer::withholds_pictures`, `placed`) and `video/window.rs`
(`Pictures::look`, `Pictures::screen`); the pictures of GTK 4, Qt, the C ABI window
(`quorra_window_controller`) and winit. Clause: ISO 32000-2 §13.7.2.3.5, Table 344. Completes ADR
4071 decision 3; builds on ADRs 3889, 3595, 4072.

## Context

> If the Snapshot entry exists, the image it describes shall be displayed in place of the current
> artwork. Because the snapshot image should be integrated by the player with other elements, such
> as user interface controls for video playback, the colour space of the image may be modified by
> the interactive PDF processor.

The page draws the image while a player holds the clip (ADRs 3889, 4071), but every window's
picture player painted the video's pictures over the rectangle regardless, covering it.

## Decision

1. **The core says it with the clip.** `Associated::snapshot` is true where the activation invoked a
   view naming an image — the same condition under which `in_hand` shows it — and crosses the
   confined protocol as one more byte of the rendition record.
2. **The player holds the pictures back, not the clock.** While `Shown::snapshot` holds, the clock
   still takes each picture as it falls due, so the sound it follows, the bar's time and the clip's
   end go on; no window converts, uploads or places one (`placed` answers `None`), and each look that
   took one counts as a change so the bar is drawn again.
3. **The bar is drawn over the image** — the clause's "integrated by the player with ... user
   interface controls for video playback". The windows locate the bar by the clip's rectangle
   (`Pictures::screen`), not by a picture held up; the C ABI's `quorra_window_controller` answers for
   the clip in hand on a page now placed.
4. **A clip in a window of its own** (Table 338's `Windowed`) shows its background and bar there and
   no picture: the artwork the image replaces is the clip's wherever it is shown.
5. **The colour-space permission is still not taken** (ADR 3889 decision 5).

## Consequences

13.7.2.3.5 is `implemented`, tested in the host and in all four windows' harnesses, each seen
failing with the core's flag off. A window that converted every withheld picture would pay for
pictures nobody sees; none does.
