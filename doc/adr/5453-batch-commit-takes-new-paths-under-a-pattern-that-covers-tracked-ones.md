# ADR 5453 — `batch.sh commit` takes a new path under an ignore pattern that also covers tracked ones

Status: accepted, 2026-12-09. Session 2656, a measure round.
Context: ADR 5429 (the specifications behind tracked links), ADR 1313 (the population is staged by
name and counted), record 2653.

## Context

`tools/batch.sh`'s population — what `commit` stages, `close` refuses to destroy and `export` takes —
was `git status`'s listing. `git status` never names an untracked path an ignore pattern matches.
ADR 5429 made `/doc/*.pdf` and `/doc/md/*` patterns that match 32 *tracked* links, so a new link
there is a file the batch owns and the listing cannot see: round 2653's 32 links were left out of
its commit and staged with `git add -f` by hand. A changed or deleted tracked link was never the
problem — `git status` reports a tracked path whatever the patterns say.

## Decision

A pattern that matches a tracked path does not decide alone. `shared_pattern_paths` reads which
patterns do (`git ls-files -ci --exclude-standard` through `git check-ignore -v`), lists the
ignored untracked paths (`git status --ignored=matching`, which names an ignored directory once
rather than walking it), and keeps those whose matching pattern is one of them, as `!!` records of
the population. Two kinds stay out:

- a path under a pattern no tracked path matches — a build directory, `.cargo/`, `__pycache__`;
- a link to the main checkout's copy of the same path, which is what `open` and `worktree.sh`
  make for each local-only document, under the very same patterns.

`commit` stages with `git add -f`, safe because every pathspec is one literal population path.
`check` reads `!!` paths as added files, as it reads `??`.

## Cost

Two `git check-ignore` passes per population read, about a quarter of a second on a lane. A
local-only document copied into a worktree as a file rather than linked would now be committed;
nothing in `tools/` does that, and the count `commit` prints names it before anything lands.

## Test

`commit_takes_a_new_path_under_an_ignore_pattern_that_covers_tracked_links` in
`tools/conformance/tests/batch.rs`: a new link, a removed and a retargeted tracked link, a new
tracked file, an `open`-made local link and a file under an unshared pattern. Main's script
counted 3 of the 4 and committed without the new link.
