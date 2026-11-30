# 4074 — The rich media rows state what the code does, and two go back to partial

Session 2409. Status: **accepted**. Code: `doc/conformance/ledger.toml` (the 13.7 rows),
`doc/todo/65-the-remaining-frontier.md`, `tools/conformance/tests/ledger_notes.rs`
(`the_rich_media_rows_state_what_the_players_do`). Review 2391 finding Y06; amends ADR 3883.

## Context

ADR 3883 settled every rich media row, but two leaf notes still described the tree before the
players took the assets: 13.7.2.3.1's said /Configurations and /Views "are not built" and that a
`Sound` or `Video` configuration "is planned in `doc/todo/80`", and 13.7.2.3.2's was headed "the
assets are listed and saved as embedded files, and never handed to a player", while
`pdf_model::media::rich_media::activated` hands the chosen instance's asset to the players. The
brief asked each 13.7 row's status to be read against the code it names.

## Decision

1. **13.7.2.3.1 and 13.7.2.3.2 state what is**: /Configurations and /Views are where the activation's
   configuration and the invoked view are taken from (ADRs 3820, 3867, 3881); an asset an instance
   of the activated kind names is played and not handed out as well, and otherwise listed and saved
   (ADRs 2399, 3855). Each row names `media/rich_media.rs` among its code.
2. **13.7.2.3.5 is `partial`.** The snapshot stands above Table 338's background (ADR 4071), but a
   video's pictures, painted by the windows' players, still cover what the clause displays "in
   place of the current artwork". The hosts' remainder is mapped in `doc/todo/65`'s bucket 4.
3. **13.7.2.3.3 is `partial`.** Its note claimed Table 342's /Subtype default — "the run time shall
   determines the scene type by referring to the type of asset file specified by the first element
   in the Instances array" — but `instances` reads the first instance's /Subtype name (review 2391
   finding Y16). Mapped in bucket 6.
4. **13.7, 13.7.2 and 13.7.2.3 are aggregates** over those two, their notes opening "Aggregate of
   the rows below" (ADR 1599). 13.7.2.2.5's note quotes §13.7.2.2.5's toolbar sentence (ADR 4072),
   and 13.7.2.2.2's says a page's refusal is said (ADR 4073).
5. **A gate holds the shape**: `the_rich_media_rows_state_what_the_players_do` fails a settled or
   partial 13.7 row whose note says "never handed to a player", "are not built" or "is planned in",
   or that says its content is played and names no `media/rich_media.rs`.
