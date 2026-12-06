# 4789 — A test of what a window shows states the player it shows for

Session 2573. Status: **accepted**. Records 2565, 2567 and 2569; ADRs 3417, 3545, 3587, 4750.

## Context

viewer-gtk's `host::shown_here::a_floating_window_of_its_own_shows_the_clip_in_the_gtk_window` and
`a_full_screen_window_goes_on_the_monitor_its_specifier_names_in_the_gtk_window` passed in a
whole-workspace nextest and failed under a `-p` set, saying the rendition "plays a sound in no
window". No feature decides it. `Opening::start` settles the window's `Hearing` with
`Hearing::of_a_window_opening_windows`, which asks `viewer_host::sound::helper::missing()` whether the
program `quorra-sound` lies beside the test binary (ADR 3417). A workspace build builds that binary;
a `-p viewer-gtk` build does not, so the window was told it plays nothing itself, every clip was
judged for this machine's player (§13.2.2), and the two renditions that must open a window of their
own (Table 294's `/MH /W` 0 and 1) were not viable. Reproduced with only `pdf-media-worker` built:
both fail, each saying the sentence above.

## Decision

1. `Opening::start` keeps its look for the helper, and a private `Opening::start_hearing` takes the
   `Hearing` from its caller.
2. `shown_here`'s harness states `Hearing::HereWithPicturesInWindows(media_window::SCREENS)` — what
   GTK's window is with its helper beside it — and plays the clip's sound into the recording double
   it already installed. Whether the helper was built is the build's, and no assertion here is about
   it; `played_here` keeps the tests of a missing helper.

## Consequences

The seven `shown_here` tests pass with `quorra-sound` unbuilt. The worker requirement (ADR 4750's
`require(&MEDIA)`) still holds: the media worker decodes the pictures and is a program the test
needs.
