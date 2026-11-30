# 4087 — The run that ends a backward group is a run, and its wall is a run's

Session 2413. Status: **accepted and built**. Code: `pdf-media-worker`'s `client/video.rs`
(`backward_run_media`, `MAX_RUN_MEDIA_SECONDS`). Test:
`client::video::tests::the_run_that_ends_a_backward_group_counts_at_most_a_run_s_media_time`.
Supersedes ADR 3930's sentence "so its wall is at most 33 s whatever the file states", which was
false for one run; review 2391's finding Y10.

## Context

ADR 3930 caps each unit's share of a run's media time at a second and concludes that, a run being
at most `MAX_UNITS_PER_RUN` (32) units, a run's wall is at most 33 s. The run that ends a group
played backward was not counted by its own units: it was given the media time of the whole group,
because it is the run that lets the group's held pictures out. A group's length is bounded only by
`MAX_GROUP_PARTS` parts of `MAX_GROUP_BYTES / planes` pictures, so a 16 by 16 picture's group
reaches `MAX_ACCESS_UNITS` (2^20) units and its last run's wall about 2^20 s — twelve days, and the
deadline that hands a slow decoder off never fires.

## Decision

**A backward run's media time is counted by `backward_run_media`, and the run that ends a group
counts the group's but never more than `MAX_RUN_MEDIA_SECONDS`** — `MAX_UNITS_PER_RUN` times
`MAX_UNIT_MEDIA_SECONDS`, the most any other run counts. So every run's wall, forward or backward,
is at most 33 s whatever the file states, which is the sentence ADR 3930 meant.

**Why the group's time, capped, and not the run's own.** What the ending run does past its own
units is let out pictures already decoded: copies of at most `MAX_GROUP_BYTES` of planes, which the
one-second processor budget covers many times over, and the time the caller holds a picture is not
counted at all (ADR 3902). Its own units would therefore do. Counting the group's, capped, keeps the
wall every group of up to 32 seconds already had, so no honest clip a person plays backward is
handed off where it was not before, and the cap is the same number every other run is held to.

## Cost

A backward group stating more than 32 s whose decoder needs more than a run's own media time plus
32 s for its last run is handed off where it was not. That decoder had already fallen behind by
more than the deadline is for (ADR 3527).
