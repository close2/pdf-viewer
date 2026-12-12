# 6781 — The Windows face replaces a page and sets the information through `create_replacing`

Session 2822. Status: **accepted and built** (`crates/pdf-projfs`). Supersedes ADR 6749's point 6
for a first write into a projected file. RFC 0003 section 5.2; A1404, A1532; ADRs 4155, 4231,
4232, 4233, 6749; `doc/todo/35`.

## Context

A copy onto a name that exists reaches Windows' Projected File System as a first write into a
placeholder: `PRJ_NOTIFICATION_FILE_PRE_CONVERT_TO_FULL`, asked before Windows makes the file the
writer's, and then, once the handle closes, the close after a write that ADR 6749 already asks
for. ADR 6749 refused the first. The FUSE face reaches the same meaning from its open for writing
of a name the tree showed, `Vfs::create_replacing` (ADR 4232), and KIO from `put` with
`Overwrite` (ADR 4233): onto `pages/NNNN.pdf` it replaces the page the last listing showed under
the name with the copied document's pages, bound as a deletion is (A1532, A1404); onto
`meta/info.json` it sets the §14.3.3 entries the file states.

## Decision

1. **The first write is asked of the core and staged then.** The face resolves the name, asks
   `Vfs::overwrite_meaning`, and where it is `ReplacePage` or `SetInformation` stages
   `Vfs::create_replacing` and keeps the staged write under the name Windows asked in. Staging at
   the question binds the name as the FUSE face's open does, to the page the last listing showed,
   whatever a listing before the close renumbers; and the core's refusal — a tombstone's
   not-found among them — reaches the program that writes, before any byte is written.
2. **The close writes the staged replacement**: the file's bytes in 1 MiB chunks through
   `write_at`, then `flush` and `release`, the FUSE face's order. A commit is discarded from the
   root by the next `forget_all`, as a copy's is (ADR 6749 point 4).
3. **Every other first write is refused by name**: an embedded file's name, which no verb
   replaces (the core answers that the name exists, and the face says so as "access denied"), and
   a derived file, which is the document's to generate.

## Cost

- Windows does not tell the face whether the writer truncated: the file at the close is what it
  holds then, so an append onto a page replaces the page with whatever document the hydrated
  bytes and the appended ones make, or is refused as not a document. The FUSE face's staged
  write starts empty for the same reason (ADR 4232).
- A replacement the core refuses at the close leaves a full file under the page's name, which
  Windows serves instead of the page until the projection stops: it is the person's, logged with
  the core's sentence, and removed by `clear`.
- A write allowed and never closed holds its staging until the projection stops.
