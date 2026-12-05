# 2550 — A freed object joins the free list under its next generation

2026-12-05, worked in the worktree `pdf-viewer-lane3`, on branch `round-2546` at `6accfb471`
(round 2546, rebased on 2547). Record 2546's left finding 1.

- ADR 4633: `write::incremental_update_freeing` wrote a deleted object as `0000000000 65535 f`,
  §7.5.4's second mechanism. The clause says of a deletion that the entry "shall be added to the
  linked list of free entries" and its generation "shall be incremented by 1". An update that frees
  now restates object 0 at 65,535 and threads the freed entries in at the head, ascending, the last
  linking to the head the file's newest statement of object 0 named (Annex H.7.4's stage 3 where
  that is 0), in the table's first field and Table 18's type 0 second field. No earlier link
  changes, which answers ADR 3018's reason for the detached entry; this supersedes it.
- An object already at 65,535 has no next generation: its entry keeps 65,535, the number that
  "shall never be reused", and still joins the list, because "shall be added" names no exception.
- `xref::SectionRecord::free_list_head` carries a section's object 0 link: read in a classic
  table's `f` branch and, for a stream, from object 0's record found by its place in `/Index`
  outside the record loop. Nothing resolves through it and nothing on the opening path asks.
- A file written whole numbers without a gap and writes no freed object, so object 0 linking to 0
  is its whole list; a test now says so.
- Fixtures first: `a_freed_object_joins_the_free_list_under_its_next_generation` (two updates,
  both forms) and `a_freed_object_at_the_last_generations_is_never_reused` failed on the old
  writer (`[(4, true, 0, 65535)]` against the chain); `a_fresh_copy_states_object_zero_as_the_whole_free_list`.
- The branch did not compile its walk: the rebase onto 2547 left `pdf_ua_claim.rs`'s fresh-copy arm
  as `Seen::Refused` where 2547 had given it a reason; it now names the refusal.

**Left.** (1) The viewer's save and `pdf-vfs` pass no language yet (record 2546). (2) Record 2543's
findings 3 and 4.

**Gates.** fmt 0; clippy `-D warnings --all-targets` over pdf-syntax and pdf-transform 0 (its first
runs failed `too_many_lines` and fixture arithmetic); `platform-check.sh --lint
x86_64-pc-windows-gnu` 0; the four worker bins 0; nextest `--lib --bins --tests -j 8` of
pdf-syntax and 31 of its 32 reverse dependents, all but `render-gpu` (it owes its scripted RX 580 run),
under `xvfb-run -a`: 9884 passed, 0 failed, the manifest expecting none; rustdoc of pdf-syntax and
pdf-transform 0; `fuzz` 0; the PDF/UA walk 0, every operation's (c) 0 (ReplacePage (a) 201 (b) 29 refused 13,
its five veraPDF refusals gone); `cargo test -p conformance --no-fail-fast` 0 after `git add -N`,
its first run failing `repair_census` on three unmarked defaults in `xref.rs`, now marked.
