# 4097 — A clip waiting for its sound is looked at again before it holds a picture

Session 2415. Status: **accepted and built** in `crates/viewer-host/src/video.rs`
(`VideoPlayer::next_due`). Context: RFC 0015 section 6, ADRs 3545, 3555, 3562.

## Context

A clip's pictures follow its sound's heard time (ADR 3555), so `VideoPlayer::due` takes no picture
from the decoding thread's queue while the sound has not begun. `next_due` returned "look again
shortly" for a waiting sound only once a picture was already taken; with none taken it returned
`None`, leaving the next look to the decoding thread's wake.

That wake is spent. The decoding thread wakes the window once per picture it queues, and stops
when the queue's `AHEAD` places are full. Where every one of those wakes came while the sound was
still waiting — which is what happens when the media worker's answer about the sound is slower
than its first pictures — each look took nothing, nothing was armed, the thread sat on a full
queue, and the sound's start or refusal, which wakes the sound's window path and not the
pictures', woke nothing here. The clip said it was showing its pictures and never showed one.

This is the GTK poster test's failure in full-workspace runs (rounds 2407, 2409 and 2411): the
clip has no sound track, so its sound is refused, and under load that refusal came after the
pictures. The window state at the two-minute limit was a clip in hand with a controller, no
picture, no poster and no end. The test was not racing the clip's end: Table 307's `/Mode /Open`
gives the clip an infinite duration, which holds its last picture until it is stopped.

## Decision

`next_due` asks whether the sound is waiting before anything else, and while it is, answers a look
at `WAITING_LOOK` whether or not a picture is in hand. Qt's and the C ABI's windows, which look on
a timer (`next_due_unwoken`), were already covered by `DECODING_LOOK`; GTK's and winit's, which
wait for the wake, are covered now.

The unit test `a_clip_waiting_for_its_sound_is_looked_at_again_before_it_holds_a_picture` fails
without this. With it, 24 copies of the GTK poster test run side by side passed 144 of 144, where
they failed 9 of 144 before.

## Cost

A window polls every `WAITING_LOOK` while a running clip's sound is still being decoded or its
device is opening. It already did once a picture was in hand, so this lengthens that by the time
before the first picture.
