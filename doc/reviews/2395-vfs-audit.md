# 2395 — The virtual file system audited

A read-only audit of main at `8f01d8ddd`. It built nothing and ran no gate. I worked in the worktree
`pdf-viewer-audit3`.

The question is whether the PDF-as-a-folder view holds as a file system that a person and other
programs use. The areas were: the names it lists (safe, unique, stable), reads that return exactly
the decoded bytes or fail loudly, writes that commit atomically as an incremental update and are
never lost, consent at the reader's level, concurrent readers and writers, invalidation when the
file changes underneath, the permissions reported, bounds on large documents and many-file ones,
and what the KIO worker trusts. The evidence is the code, read by hand. Each finding names the
failing test that a fix round writes first.

The findings are in `doc/reviews/2395-vfs-audit/findings.json`, ids `2395-F01` to `2395-F19`:
**19 findings: 3 high, 8 medium and 8 low.**

## The findings

| id | severity | one line |
|---|---|---|
| F01 | high | Attachments are addressed by a document name that is not unique: an annotation's or `/AF` file's name is its `/UF`, and the lookup takes the first match on name *or* file name. A suffixed name (`photo.jpg~2`) reads the other file's bytes, and deleting it removes a different name-tree entry. |
| F02 | high | A commit's prefix check reads the file again after the worker's answer, and nothing holds the file from the check to the rename. Two mounts (two KIO workers) can both commit, and one edit is lost with both reporting success. A foreign revert to an earlier revision passes the check and is undone. |
| F03 | high | Page deletion is by position, so a multi-select delete in a file manager deletes the wrong pages (0002 and 0005 from one listing delete pages 2 and 6). RFC 0003 refused `mv` for this storm and admits it for `rm`. |
| F04 | medium | In a document of 10 000 pages or more, `00001.pdf` is listed and never resolves: `path::ordinal` holds a spelling to the *minimum* width, and its unit test asserts it. The comments say the opposite. |
| F05 | medium | Attachment names keep Unicode after sanitising, but `path::components` refuses any byte outside ASCII, so `Größe.txt` is listed and answers ENOENT to read, delete and write. |
| F06 | medium | The commit's temporary file is `File::create` at a predictable name: it follows a planted symbolic link, it is world-readable until the chmod, and it is left behind after a crash. |
| F07 | medium | A document reached through a symbolic link has the link replaced by a regular file; the target never gets the update. The group, ACLs and extended attributes are dropped too. |
| F08 | medium | The KIO worker sends no `KDirNotify` after a commit, which RFC 0003 section 5.4 requires and section 5.2 relies on. |
| F09 | medium | KIO `put` buffers the whole upload with no ceiling before the core's 512 MiB check, and the bytes are held three times at the peak. |
| F10 | medium | A staged write shadows an existing file for every reader: while a page is being inserted at 0003, `pages/0003.pdf` reads the half-written insertion. |
| F11 | medium | Making attachment names unique costs on the order of n³ comparisons, unconfined: 4096 annotations named `x` in a small document. |
| F12 | low | Collision suffixes follow inventory order, so a name moves to another attachment after an unrelated edit. |
| F13 | low | A commit whose rename succeeded but whose next generation failed reports failure, and its retry applies an `info.json` write twice. |
| F14 | low | `listDir` says 0444/0555 and `stat` says 0644/0755 for the same entries; neither reports a time or an owner. |
| F15 | low | KIO `put` ignores Overwrite: answering "overwrite" for `pages/0002.pdf` inserts a page. |
| F16 | low | The worker's page count sizes a broker allocation before the entry ceiling is checked. |
| F17 | low | The generation key and the bytes come from two opens, and an in-place foreign writer changes bytes under a generation still being served. |
| F18 | low | The staged-bytes ceiling is per write, and the number of writes in flight has no limit. |
| F19 | low | An early close of a duplicated descriptor commits a truncated attachment. |

## Fix groups, in order

1. **`vfs-commit-transaction`** (F02, F06, F07, F13, F19). Hold an exclusive advisory lock on the
   document from the key read to the rename. Read the key again under that lock and require it to
   equal the generation the update was computed from. Check the prefix against that generation's
   own bytes. Open the temporary file with `create_new` and the document's mode. Resolve the path
   through a link before replacing it. A commit that renamed is a commit, even if the next
   generation fails to build.
2. **`vfs-attachment-identity`** (F01, F05, F11, F12). Address an attachment by its position in the
   generation's inventory, never by a name, and delete only what has a tree key. Let a path
   component carry printable UTF-8. Keep the unique names in a set.
3. **`vfs-page-names`** (F03, F04). The width bug is a few lines. Positional deletion needs the
   owner's word, because RFC 0003 section 5.2 states it: `doc/questions/Q1404`.
4. **`kio-face`** (F08, F09, F14, F15).
5. **`vfs-staged-visibility`** (F10), **`vfs-bounds`** (F16, F18), **`vfs-generation-key`** (F17).

## What held

- **No name escapes its directory.** Every path a face passes goes through `path::components`,
  which refuses `.`, `..`, empty components and every byte outside printable ASCII. The tree
  writes nowhere on the file system except the backing file. Attachment names are sanitised
  before they are listed. The worker's image names are 2385-W04's, and are not filed again here.
- **`check_appended` is on the one path that writes.** `apply_update` is the only caller of
  `Backing::commit`, and both write verbs (`flush`, `remove`) go through it. The C ABI exposes
  only `write` and `remove`.
- **An abandoned write leaves the document untouched.** `touch` and a second `close` are not
  commits.
- **A torn rename cannot happen.** The temporary file is synced before the rename, and the
  directory after it.
- **Within one mount the lock serialises commits.** A staged attachment rebases across our own
  commit and is `ESTALE` across a foreign one.
- **The cache is keyed by generation, and a new key empties it before anything is answered.**
- **Consent is asked through KIO's modal channel at `ask`, and the yes is spent by one query.**
- **Reads are loud.** A worker refusal, an absent answer and a wrong-shaped answer each reach the
  face as an error with a sentence.

## What was read, and what was not

Read: all of `crates/pdf-vfs/src` except `wire.rs`, `confined.rs` and `serve.rs` (2385 audited
the protocol). From `worker.rs`, only the attachment, page-count and write arms. From
`crates/pdf-vfs-ffi/src`, `split` and `Mount::open`, and `grep` of the write verbs. All of
`kio/src/pdfworker.cpp`'s verbs. In `pdf-transform/src/attachments.rs`, the `List`/`Save`/`Remove`
arms and `every_home`. In `pdf-model`, the attachment names and the page count's bound. RFC 0003
sections 4, 5.2 to 5.4, and the previous VFS findings (2307-S03, 2315-E11, 2317-C03, 2342-H07 and
H09, 2366-Z06, 2385-W04, W05 and W08, 2387-Y34), none of which is filed again.

Not read: the tests and examples under `crates/pdf-vfs` (they were searched with `grep` only),
`layout.rs` beyond its write mapping, `kio/test`, and the worker's `InsertPages`/`SetInformation`
arms in `pdf-transform`.
