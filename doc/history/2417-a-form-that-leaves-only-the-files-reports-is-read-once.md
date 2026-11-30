# 2417 — A form that leaves only the file's own reports is read once a page

Round 2417, in the worktree `pdf-viewer-lane4`, on main at `57227601d`. It took round 2410's two
`page` fuzz timeouts and five slow units. ADRs 4103 and 4104; Q1480
unused. Each test was seen to fail on main first (killed at 70 s), then the fix.

- **The cause.** Both timeouts are the forty-level `/F Do /F Do` fan-out with one form that no
  longer parses: §7.3.10 reads it as null, the `Do` above reports "/F is not a stream" at every
  reading, and ADR 4075 left any form whose reading reports undecided. 2^19 and 2^37 readings.
- **The decision** (ADR 4103). The page's reports and its repair log are sets, so a report every
  reading would say identically is said completely by one reading. Three kinds are admitted: a
  `Do` naming no stream, a reached form's unusable `/Matrix`, `/BBox` or `/Resources`, and an
  unknown keyword (a compatibility section is the stream's own). Such a form is read once a page,
  under each object it is reached through, and left unread after. A marked-content sequence's
  `enclosed_a_refusal` is the invocation's, so the one reading's count of notes raised is raised
  again at every unread `Do`; removing that line fails the control.
- **Left to the reading** (ADR 4104): a nesting past `MAX_FORM_DEPTH`, `Text`'s count of operations
  shown with no font (slow unit `4ebcaa2b`, 6.7 s in a debug build), a damaged stream's report,
  which names the invoking label. The three `form_bomb` slow units are a 41.9 MB group read twice
  under `max_stream_len`: linear and bounded.
- Tests in `tests/hostile_budgets.rs`: five fan-outs and two controls passing on main and here.

**Probe, debug build.** Timeout `c7d59ffc` 9.8 s to 10 ms; `e71b2eb1` past 40 s to 5.6 ms; slow
unit `bca1dd30` 443 ms to 1.9 ms.

**Fuzz.** The ten-minute `page` run over round 2410's corpus plus its seven artifacts waited for
the heavy-walk lock behind the train's clock runs for over an hour, and had not started when the
round's wall budget ran out; left queued, its result is the merge's to read.

**Launch.** Counted once on the final source: exit 0, 37 banded, 0 outside. First frames against
round 2414's count: 0.0, -0.1, +2.3, -1.1, 0.0 and 0.0 thousand instructions, the same spread
2414 showed against 2410 with no change on the path, so no callgrind A/B was run.

**Gates.** Over `-p pdf-model -p viewer-confined -p conformance`: fmt, clippy `-D warnings
--all-targets`, rustdoc and `cargo build -p pdf-sandbox --bins` exit 0. nextest `--lib --bins --tests`
over those and pdf-model's 26 reverse dependents: 7718 passed, 2 failed, 79 skipped. The two
failures pass alone (`viewer-gtk`'s Xvfb readiness in five seconds, `viewer-device`'s
scene built ahead) and are outside `expected-failures-current.json`, which this round leaves
unchanged. `cargo test -p conformance` failed twice on this record's draft and passes on the final
text.
