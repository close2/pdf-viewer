# 2413 — A run's wall and a worker's requests are bounded for its life

A fix round on main at `b29e8be2e`, in the worktree `pdf-viewer-lane3`. It took review 2391's two
budget findings of group G1 (Y10, Y11), principle 3's time and memory budgets. Each got a test that
was first run against the tree without its fix and seen to fail. ADRs 4087 and 4088 record them.

- **Y10.** A backward run's media time is counted by `backward_run_media` in
  `pdf-media-worker`'s `client/video.rs`; the run that ends a group counts the group's but no more
  than `MAX_RUN_MEDIA_SECONDS` (32 s), so every run's wall is at most 33 s whatever the file states.
  Test `client::video::tests::the_run_that_ends_a_backward_group_counts_at_most_a_run_s_media_time`
  failed with a wall of 100 001 s for a group of 100 000 units stating `u32::MAX` at time scale 1.
  ADR 4087 supersedes ADR 3930's "at most 33 s" sentence, which held for every run but that one;
  3930 gained a pointer line and nothing else.
- **Y11.** `confined-transport`'s `Host` keeps `requests_brokered` for the worker's whole life, so
  neither another exchange nor another frame of a stream starts the count again. The bound stays
  4 096, argued per life in ADR 4088; past it a request is answered with nothing offered and the
  worker draws from the compiled-in faces. Test `tools/stream-witness/tests/host_frames.rs`'s
  `resource_requests_are_counted_over_the_worker_s_life` failed with 8 192 broker calls.

No public type changed. An honest document's behaviour is unchanged on the launch path, so no
launch was run.

Ledger: 13.4 remains `implemented`; the font port is no clause's row.

**Gates.** fmt 0 and clippy `-D warnings --all-targets` 0 over `-p pdf-media-worker -p
confined-transport -p stream-witness`; `pdf-sandbox --bins` 0; nextest `--lib --bins --tests` 0
(2459 passed) over those three and the reverse dependents `pdf-script-worker`, `viewer-confined`,
`pdf-transform`, `pdf-vfs`, `pdf-fuse` and `viewer-host`, whose failures equal
`expected-failures-current.json`'s (none); rustdoc `--document-private-items` of the three 0;
`cargo test -p conformance` 0.
