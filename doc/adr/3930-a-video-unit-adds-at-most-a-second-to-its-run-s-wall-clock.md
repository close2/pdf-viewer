# 3930 — A video unit adds at most a second to its run's wall clock

Session 2310. Status: **accepted and built**. Code: `pdf-media-worker`'s `client/video.rs`
(`MAX_UNIT_MEDIA_SECONDS`, `unit_media`, the three sums that feed `wall`). Test:
`client::video::tests::a_unit_s_stated_duration_adds_at_most_a_second_to_its_run_s_wall`. Amends ADR
3527's deadline; review 2307's finding S16.

**Amended by ADR 4087 (session 2413): the run that ends a backward group counted the whole group, so the sentence "its wall is at most 33 s whatever the file states" held for every run but that one; ADR 4087 makes it hold for all.**

## Context

A video run's wall clock is `PROCESSOR_BUDGET` (one second) plus the run's media time (ADR 3527, as
ADR 3902 counts it), and the media time was the sum of the durations the file's `stts` states — a
32-bit count of ticks a unit, over the file's own time scale. A clip stating `u32::MAX` ticks at a
time scale of one granted its run 4 294 967 296 s, so the deadline that hands a slow decoder off to
the machine's player never fired. The worker is confined and killable, so this is processor time
held, not an escape; it is still a time budget the file sets for itself, which principle 3 forbids.

## Decision

Each unit's contribution to a run's media time is capped at `MAX_UNIT_MEDIA_SECONDS`, one second, in
the track's own ticks, before it is summed — in all three places a run's media time is summed (the
forward runs, a backward group, and a backward run's own). A run is at most `MAX_UNITS_PER_RUN` (32)
units, so its wall is at most 33 s whatever the file states.

**Why one second a unit.** Decoding a unit is work in proportion to its bytes, not to how long the
file says it is shown: a still held for ten seconds costs the decoder what a frame held for a
fortieth does. ADR 3527 states the deadline as stopping "a decoder that falls behind real time by
more than a second" (RFC 0015 section 4.1), and a decoder that needs more than a second for one picture is behind any rate a person watches as
motion, whatever the file states. A unit that states less than a second counts whole, so every clip
of an ordinary frame rate keeps exactly the wall it had.

## Cost

A clip of long-held stills whose decoder is slower than a picture a second is handed off where it
was not before. That decoder was already outside what the deadline is for.
