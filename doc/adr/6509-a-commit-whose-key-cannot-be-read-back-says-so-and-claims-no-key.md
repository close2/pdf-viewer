# 6509 — A commit whose key cannot be read back says so, and claims no key as its own

Session 2788. Status: **accepted**. Context: CLAUDE.md principles 1 and 3; review 2315 finding E11;
review 2395's F13 (a write that landed is reported as landed) and ADR 0864 (a write staged before
this mount's own commit is rebased rather than refused). Code: `crates/pdf-vfs/src/writing.rs`
(`apply_update`), `mount.rs` (`current_in`'s provenance), `commit.rs` (`OwnKey`). Test:
`crates/pdf-vfs/tests/a_commit.rs`, `a_commit_whose_key_cannot_be_read_back_says_so_and_claims_no_key_as_its_own`.

## Context

After a commit replaces the document, the mount reads the file's generation key and keeps it as
its own, so the generation built for that key is `Provenance::Ours`. The read was
`held.ours = self.backing.generation().ok()`: an error became "no commit of ours", and nothing said
it. The finding's premise held in part. The error was lost; but the next generation was not read
as somebody else's edit, as the finding said. The commit had just set `held.current` to `None`, so
an absent own key made it `Provenance::Opened`, which counts no foreign edit. So an edit by
another program landing in that window was not counted either, and a write staged before it was
rebased over it where `Staged::foreign_edits` exists to answer `ESTALE`. Failing first: with a
backing whose key fails once after a commit, the commit reported no `unserved` sentence.

The finding's suggested change, propagating the error with `?` as `VfsError::Backing`, is the
defect review 2395's F13 removed: the replacement is the commit, and an error from `flush` would
tell `close(2)` that a write which landed did not, and a second `flush` would apply it again.

## Decision

- **The key is the first thing read back, and its error is reported as every other failure to
  read the new file is**: `Committed::unserved` and a warning carry the sentence, with the
  file system's error in it, and `Committed::to` is `from`'s key, as `unserved`'s documentation
  already stated for a key that could not be read.
- **No key is then this mount's own.** `Serving::ours` becomes `OwnKey`: `Absent`, `Read(key)` or
  `Unread`. After `Unread`, the next key the mount meets is counted as another program's edit
  (`Provenance::Foreign`, `foreign_edits` stepped). That edit may be one, and nothing can tell
  it from this mount's own. What it costs is a write staged before the commit: it is `ESTALE`
  rather than rebased, which `close(2)` reports. That price falls only where the file system
  would not state a file just written, which is a program renaming or removing the document, or
  storage failing. Reading the next key as ours would instead let a staged write supersede
  somebody else's edit without a word, which is the one outcome `foreign_edits` exists to stop.
- The sentence says so: "…; the next operation reads it again, as another program's edit,
  because the key this write left could not be read". Where the key was read and the generation
  could not be built, the sentence is the one it was before, word for word.

## Consequences

- Review 2315 E11 is closed. `apply_update` discards no error, and every `OwnKey` state decides a
  provenance.
- `Backing::commit_over` still returns no key. A backing that could return the key of the file it
  wrote, from the descriptor it renamed, would close the window between the rename and the read
  as well. That changes a public trait's every implementation, and it is its own decision.
