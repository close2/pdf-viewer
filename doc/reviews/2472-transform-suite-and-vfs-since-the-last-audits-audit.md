# 2472 — The transform suite and the virtual file system audited since the last audits

This is a read-only audit of main at `5abd33ff2`. It built nothing and ran no gate. I worked in the
worktree `pdf-viewer-audit`.

The question is what changed in `pdf-transform`, `pdf-vfs`, `pdf-vfs-ffi` and the KIO worker since
`a9e3fe024`, outside fixtures and tests: about 5,800 added lines in the three crates and 440 in
`kio/`. The main subjects are:

- the command line's staged outputs and what they may replace (ADRs 4131 to 4134, A1413);
- the redaction reaching a direct page and removing the signatures it breaks;
- the page overwrite as one update (`update::Edit::ReplacePage`, ADRs 4231 to 4233, A1532);
- the VFS commit's replacement file, its lock and its sweep (ADRs 4207 and 4208);
- the page-name binding (A1404, ADR 4240);
- the KIO face's streamed `put` and its overwrite wording (ADRs 4155 to 4158, 4241, 4253);
- the archive remedies' new modules.

I read the code the way a person whose files these tools write would read it. The priorities were
data loss, a mark this program invented, and a redaction that leaves content recoverable. Each
finding names the failing test, or the measurement, a fix round takes first.

To avoid filing anything twice, I checked reviews 2335, 2363, 2385, 2387, 2388, 2391, 2395 and
2397, every other review from 2307 on that names these crates, and 2466 to 2471. Several things are
already filed and are not filed again here:

- 2395-F19, an early close committing a partial attachment (T02 is that shape for the new
  replacement verb, which a later full close can no longer repair);
- 2335-J05 to J07, a deleted page's widgets and destinations (a replaced page has the same ones);
- 2385-W06, the worker's sink requests.

The findings are in
`doc/reviews/2472-transform-suite-and-vfs-since-the-last-audits-audit/findings.json`, ids `2472-T01`
to `2472-T06`: **6 findings: 2 high, 3 medium and 1 low.**

## The findings

| id | severity | one line |
|---|---|---|
| T01 | high | `split` declines a piece whose writing failed after its sink opened, and the run still commits. `FileSinks::commit` then renames that piece's truncated hidden file onto its name, over whatever was there, under a report that calls the piece refused. |
| T02 | high | `commit.rs` says a truncated PDF copied into `pages/` "does not open". §C.4's rebuild opens it, and `replace_page` takes the result with a warning nobody sees. So a `cp` onto a page that is cut short replaces the page with whatever was recovered, and the writer's own full close is then refused `InsertedAlready`. |
| T03 | medium | `catch_unwind` in `main` is inert under `[profile.release] panic = "abort"`, which is the installed build. A panic exits 134, not ADR 4048's 6, and `FileSinks::drop` never runs, so the `.partial` files stay beside the names. |
| T04 | medium | The A1413 guard knows only positional inputs. `--attach FILE -o FILE`, and likewise `--config`, `--output-intent-profile`, `--font` and the pack files, replace the file the run read, without `--replace-input`. |
| T05 | medium | The command line renames its outputs without syncing the file or the directory. `pdf-vfs`'s `replace.rs` argues for both syncs and makes them, so after a crash a name replaced under `--replace-input` can be left empty. |
| T06 | low | The attachment listing gives out collision suffixes in the same pass that claims exact spellings. A document's own `a~2` can lose its name to the suffix of a second `a`, which leaves 2395-F12 open in another shape. |

## What held

- **The VFS commit.** `commit_over` holds an exclusive `flock` on the descriptor the key is read
  from. It compares that inode with the one the path names. It reads the key again, checks
  §7.5.6's prefix against the locked bytes (`check_appended`), and only then calls `replace`.
  `replace` writes into an `O_TMPFILE` and carries the group, the extended attributes, the ACLs and
  the mode before any byte is written. It syncs, names the file through `/proc/self/fd`, renames it
  and syncs the directory. A concurrent reader inside the mount keeps its generation, and one
  outside sees the old file or the new one. A second mount of the same document waits on the lock
  and is told `Moved`. Production uses only `commit_over`. The plain `commit`, which has no check,
  has no caller.
- **The sweep** removes only names of exactly the shape `Place::temporary` makes, and only under
  the lock, once the locked file is known to be the one the path names.
- **The page-name binding.** `ReplacePage` moves the names correctly in both the append case and
  the middle case. A failed read-back renumbers rather than guesses.
- **The attachment ordinals.** `Detach` and `ExtractAttachment` now carry ordinals over the wire.
  The broker's inventory and the worker's `RemoveAt` index the same `every_home` list.
  `Arc::ptr_eq` in `remove_at` is sound, because `Document::get` caches each resolved object once.
- **The command line's guard and commit.** Inputs are matched by device and inode, so links are
  caught. Names the document chooses go through `link(2)`, which never replaces a file. A failed
  commit takes back the outputs it had already put in place. Every verb flushes its writer before
  it returns.
- **Redaction (A834).** A direct page is refused under A1188 rather than skipped. A font only the
  region used that could not be stripped is named. Signed fields lose `/V` and the catalog loses
  `/Perms`. A cell whose every tile meets the region is refused rather than kept. `/PtData` joins
  the image entries a removal clears. Nothing here covers content instead of removing it.
- **The authoring line.** No changed verb invents marks. `ReplacePage` carries another document's
  pages. The archive's new remedies (`default_gray`, `shown_alternates`, the JPEG 2000 colour
  specification) re-express content the file holds and name each loss.
- **KIO.** `put` releases without flushing when the stream fails, so a cancelled job commits
  nothing. Overwrite is the core's `create_replacing`. An attachment overwrite is refused by name.
- **The FFI.** No new `unsafe` beyond the C entry points. Each one checks for null, and `write_at`
  refuses a null pointer that comes with a non-zero length.

## What was not read

- `pdf-transform/src/archive/` beyond the new modules' entry points (`decision.rs`,
  `colour_and_graphics.rs`, `prepare.rs` and `rewrite.rs` were only skimmed).
- `signatures.rs`, `optimize.rs` and `merge.rs`: their diffs are mostly code moving into
  `pdf_syntax::serialize::Unsigning`, which 2471 audited.
- `kio/test/` and the C example `browse_a_document.c`.
- `pdf-fuse`, except the `open` and `flush` entry points T02 needs.
- The redaction's `cut_traces` restatements against the new unsigned slots. A field or `/AcroForm`
  dictionary that `cut_traces` already restated skips its unsigning edit (`redact.rs:3893-3904`).
  Whether such a field can still carry a signature `/V` was not traced. It is worth a test in the
  fix group that next touches redaction.

## Fix groups, in order

1. **`cli-outputs-whole`** (T01, T03, T05). Give `Sinks` a way to discard one output: either
   `Sinks::discard(name)`, or a verb that declines after opening returns the name for the commit to
   skip. Make the panic path real in the release profile. Sync the staged file and then the
   directory around the rename. All three are in `files.rs` and the pass loop.
2. **`vfs-replace-validation`** (T02). A replacement, and on the FUSE face an insertion too,
   refuses an incoming document that `was_recovered()`, refuses one whose first byte is not
   offset 0, or both. Then correct `commit.rs`'s premise. A refusal that names §C.4 is louder than
   a warning no `cp` prints.
3. **`cli-guard-inputs`** (T04). Every flag that names a file the run reads joins the guard's
   inputs.
4. **`vfs-attachment-names`** (T06). Claim exact spellings in a first pass, then give suffixes in
   a second.
