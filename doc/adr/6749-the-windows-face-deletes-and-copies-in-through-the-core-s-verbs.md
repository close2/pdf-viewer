# 6749 — The Windows face deletes and copies in through the core's verbs

Session 2818. Status: **accepted and built**; point 6's refusal of a first write into a projected file is superseded by ADR 6781, and the case-blind fallback's cost is answered by ADR 6789 (`crates/pdf-projfs`, `crates/windows-projection`,
`Vfs::names` in `crates/pdf-vfs/src/directory.rs`). Supersedes ADR 5477's point 6 for the writes
it names. RFC 0003 section 5.2; A1404, A1532; ADRs 4052, 4232, 4240, 5477; `doc/todo/35`.

## Context

ADR 5477 built the Windows face to list and read, and refused every write Windows asks about.
RFC 0003 section 5.2 gives a write five meanings, and the FUSE face already reaches each through
the core: `unlink` is `Vfs::remove`, and a copy is `create`, `write`, `flush` and `release`, so the
ordinal binding (A1404), the tombstones and the append name past the listing's last (ADR 4240) are
`pdf-vfs`'s and hold per mount whichever face asks. Windows' Projected File System asks before a
delete (`PRE_DELETE`), reports a new file once it exists (`NEW_FILE_CREATED`) and, where asked to,
reports a file closed after a write (`FILE_HANDLE_CLOSED_FILE_MODIFIED`), by which point the copy's
bytes are whole on disk in the root.

## Decision

1. **A delete is `Vfs::remove`**, asked in the pre-delete callback, so its refusal is the delete's
   own failure ("access denied", "file not found") and its sentence goes to the face's log.
2. **A copy under a new name is two callbacks.** The new file is probed with `Vfs::create` and
   released, so a name the core refuses — a tombstone, a derived directory — is said in the core's
   words at once. The close streams the file in 1 MiB chunks through `create`, `write_at`, `flush`
   and `release`: the FUSE face's verbs in its order, so the staging ceiling and the transform
   seam apply as they do there. `windows-projection` hands the provider the file's path on disk
   (`Provider::written`); it still reads no byte of it.
3. **Neither answer reaches the program that copied**, because Windows reports both after the
   fact. What the core refuses is logged with its sentence, and the file stays the person's: never
   written into the document, deletable without a question, removed by `clear`.
4. **A committed copy is discarded** from the root by the next `forget_all`, with
   `PrjDeleteFile`'s dirty-data allowance (`Projection::discard`), so the name is answered from the
   core and the renumbered listing shows the page where the copy was.
5. **Looking a name up is not a listing.** The face resolves a name without regard to case by
   reading its directory for the spelling; `Vfs::list` of `pages/` renumbers, so that read would
   have turned a tombstone into the next page's name. `Vfs::names` is the same entries without the
   renumbering. Windows asks a lookup of one exact name as an enumeration too (`ren` sends one
   before it renames, seen on the notebook), so `windows-projection` asks the provider at the first
   fill, where the search expression is known, and says which it is (`Listing::Whole` for a
   wildcard or none, `Listing::OneName` otherwise); only the first is `Vfs::list`. And because a
   listing renumbers without moving the generation, the face's open files are forgotten at every
   whole listing it answers.
6. **Refused before Windows acts, with a sentence**: a rename or a link (RFC 0003 section 5.3),
   and a first write into a projected file, which is how Windows asks a copy onto an existing name
   — A1532's replacement, which this face does not yet make.

## Cost

- A copy's refusal is a log line and a file left in the folder; Windows has no channel back to the
  program that copied, as FUSE has none for a sentence.
- A copied file is read twice: by Windows into the root, then by the face into the core.
- The case-blind fallback reads current positions while a binding is in force, so a name spelled in
  another case past the pages the document now holds is not found. Windows asks in the casing it
  was given, so only a person typing such a name meets it.
- The replacement (A1532), `meta/info.json`'s overwrite and a placeholder's first write remain the
  FUSE face's; `doc/todo/35` keeps them.
