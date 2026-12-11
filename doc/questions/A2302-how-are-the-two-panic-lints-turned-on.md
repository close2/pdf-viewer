Status: complete
Given: 2026-12-11, in conversation — transcribed by the round
Owes: enable `clippy::unreachable` (allowing `#[expect(clippy::unreachable, reason = ...)]` at the five owner audit test sites with assertions unchanged) and `clippy::indexing_slicing` workspace-wide all at once (option a, with `allow-indexing-slicing-in-tests = true`), rewriting/annotating the 1,296 non-test sites in one campaign; use Sonnet instead of Opus for this mechanical lint campaign

> Q2302: all at once and state, that sonnet should be used instead of opus

Reading:
1. `clippy::unreachable`: Yes — add `#[expect(clippy::unreachable, reason = ...)]` at the five owner audit test sites (lint-form edit only, all assertions unchanged).
2. `clippy::indexing_slicing`: Option (a) — enable workspace-wide all at once with `allow-indexing-slicing-in-tests = true`, rewriting the 1,296 non-test sites to `.get(...)` / iterators or adding `#[expect(clippy::indexing_slicing, reason = ...)]` in one campaign.
3. Model policy: Use **Sonnet** instead of Opus for this mechanical lint-fixing campaign.
