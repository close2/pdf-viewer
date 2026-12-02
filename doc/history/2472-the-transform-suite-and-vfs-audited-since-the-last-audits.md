# 2472 — The transform suite and the virtual file system audited since the last audits

2026-12-02, worktree `pdf-viewer-audit`, on main at `5abd33ff2`. This was a read-only audit of what
changed in `pdf-transform`, `pdf-vfs`, `pdf-vfs-ffi` and the KIO worker since `a9e3fe024`, outside
fixtures and tests. It covered:

- the command line's staged outputs and its A1413 guard;
- the redaction's direct-page refusal and its unsigning;
- the page overwrite as one update (A1532);
- the VFS commit's replacement file, lock and sweep;
- the page-name binding;
- KIO's streamed `put`;
- the new archive remedies' entry points.

Review: `doc/reviews/2472-transform-suite-and-vfs-since-the-last-audits-audit.md`, with findings
`2472-T01` to `T06` (2 high, 3 medium, 1 low).

- **T01.** `split` declines a piece whose writing failed after its sink opened. The pass still
  commits, so the truncated piece is renamed onto its name.
- **T02.** A `cp` onto a page that is cut short replaces the page with what §C.4's rebuild recovered
  from the part copied. The writer's own full close is then refused. `commit.rs`'s premise that a
  truncated PDF does not open is false.
- **T03 to T06.** `catch_unwind` is inert under the release profile's `panic = "abort"`. The guard
  knows only positional inputs, so `--attach FILE -o FILE` replaces the file. The command line
  renames without syncing. A collision suffix can take a document's own exact spelling.

The VFS commit held: it locks, checks the prefix, writes an `O_TMPFILE`, carries the attributes and
syncs. So did the redaction's A834 removals, the authoring line, the attachment ordinals and the
KIO cancel path. No `unsafe` was added beyond the C entry points.

Nothing was fixed. No owner question was asked.

Ledger: no row moves; no code changed.

**Gates.** None ran. The brief forbids every `cargo` command in this round, and the round changed
no code: it added one review, its findings file and this record. No gate ran (0 of 0).
