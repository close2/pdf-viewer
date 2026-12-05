# 2546 — An update carries the structure of the pages it moves, and a typed language is stated

2026-12-05, worked in the worktree `pdf-viewer-lane3`, on main at `f32dff13c`. `doc/todo/81`
section 4 step 3, from record 2543's left findings 1, 2 and 5.

- ADR 4601: `update InsertPages` and `ReplacePage` carry the incoming tree into the holder's
  (`crates/pdf-transform/src/update/structure.rs`): elements under the holder's one `Document`
  or its root, keys moved past the holder's by one offset, one flat parent tree, `/IDTree`,
  `/RoleMap`, `/ClassMap` and `/Namespaces` joined; a collision declines the carry by name.
  The claim is settled as a merge settles it, and a kept part 1 claim is asked section 7.4.2's
  sequence of the written file. Corpus: InsertPages 0 → 204 kept (29 named, 13 refused).
- ADR 4602: a page `DeletePage` or `ReplacePage` takes out takes its content items, the elements
  left empty, and its parent-tree entries with it. ReplacePage 0 → 199 kept (29 named, 13
  refused, 5 third); DeletePage 11 kept, 2 named (233 refusals are one-page inputs).
- ADR 4603: `Edit::SetInformationIn { entries, language }` writes the title's language beside
  `x-default` (`xmp::Supplement::language`); `OnPage::language` (`--lang`) is the filed element's
  `/Lang`. The language comes from the person, never from a guess or the locale.
- ADR 4604: `optimize --images` (246 kept), `attachments --remove` (1 kept, 245 refused: no
  file to remove) and ADR 4219's fresh copy (246 kept) are operations of both gates.
- The walk's veraPDF workers run under `JAVA_TOOL_OPTIONS=-Xmx1g` and three processes, and a
  kept output is written as it is judged: four default-heap JVMs passed the 6 GiB tree alone.
- Fixtures first: `inserted_pages_carry_their_structure_and_keep_the_claim` (it replaces
  `inserted_pages_take_the_claim_with_them`), `a_replaced_page_…`, `a_deleted_page_…`,
  `a_language_the_person_states_keeps_the_claim`; the first three failed on the old code.

**Left.** (1) ReplacePage's 5 third outcomes are veraPDF not parsing the update: `write.rs`
writes a freed object's entry as `0000000000 65535 f` (`FREE_FOREVER`) where §7.5.4 says "The
entry's generation number shall be incremented by 1" and that it "shall be added to the linked
list of free entries"; veraPDF reads a subsection opening with that entry as object 0's and
fails the file. The same bytes with `00001` pass veraPDF. A `pdf-syntax` round. (2) The viewer's
save and `pdf-vfs` pass no language yet. (3) Record 2543's findings 3 and 4.

**Gates.** fmt 0; clippy `-D warnings --all-targets` over pdf-model, pdf-transform and pdf-vfs
0; the worker bins built 0; nextest `--lib --bins --tests -j 8` of pdf-model, pdf-transform,
pdf-archive, viewer-core, pdf-vfs and viewer-host under `xvfb-run -a`: 6791 passed, 0 failed,
the manifest expecting none; rustdoc of pdf-model and pdf-transform 0 (pdf-transform's first
run found one broken intra-doc link); `fuzz` 0; the walk 101 on ReplacePage's five third
outcomes, finding (1) above, every other operation (c) 0 — read before `carry_pages` was split
out for clippy, the rerun queued behind 2545's walks and stopped; conformance 0 after `git add
-N`, its first run failing on a Table 357 blockquote not verbatim (now prose) and this paragraph.
