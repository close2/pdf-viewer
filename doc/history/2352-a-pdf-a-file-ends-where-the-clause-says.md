# 2352 — A PDF/A file ends where the clause says, a stream is as long as it states, and part 2's identification is the target's

An audit-fix round in the worktree `pdf-viewer-audit`, over review 2341 (A01 to A05). For each
finding, a test was written first and seen to fail on the unfixed source.

- **2341-A01.** `nothing_after_the_end` (ISO 19005-4 section 6.1.3, through ISO 32000-2 §7.5.5) now
  reads the end of the file and admits four endings: `%%EOF` alone, or `%%EOF` followed by one CR,
  LF or CR LF. A missing marker fails, and so do two end-of-line markers, blanks, NULs, and data of
  any length (ADR 3977).
- **2341-A02.** `stream_length_matches_the_data` (19005-2 section 6.1.7.1, 19005-4 section 6.1.6.1)
  reads the bytes. It counts `Length` bytes from the LINE FEED after `stream`, and what follows must
  be one end-of-line marker and `endstream`. Where those bytes cannot be read, it falls back to the
  parser's data. The parser's tolerance is unchanged. A CR that Length counts before an LF is read
  as data, a choice ADR 3978 argues.
- **2341-A03.** `identification_conformance_level` compares the letter with `Examination::target`.
  A letter below the target fails (B at 2u, B or U at 2a). A letter above it waits for Q1248
  (ADR 3979).
- **2341-A04.** `/Info` and `/PieceInfo` (19005-4 section 6.1.3) and an appearance's `/N`
  (`annotations_with_extra_appearance_states`, `visible_widgets`) are now read through
  `table::states`, so a reference to no object states nothing (ISO 32000-2 §7.3.10, §7.3.7).
- **2341-A05.** The value walks behind 19005-2 section 6.1.13's limits and section 6.1.8's names
  are bounded by the document's own `Limits::max_depth` plus one, and no longer by a silent 64
  (ADR 3980).

The veraPDF corpus cross-check (`-p pdf-archive --test corpus`) printed the same report before and
after the change: no verdict moved. Its fixtures do not reach these shapes, which is the trap-8 gap
the review named.

Ledger: no status changed. The rows are `pdf_archive`'s table rows and were already `Implemented`.
Review 2341's A06 census of untested rows falls by A01's and A02's rows.

**Gates.** fmt 0 and clippy `-D warnings --all-targets` 0 over `-p pdf-archive -p pdf-syntax -p
conformance`; nextest `--lib --bins --tests` of `pdf-archive` and `pdf-syntax` 0, with no failures
and an empty manifest; rustdoc `-D warnings --document-private-items` of `pdf-archive` 0; `cargo
test -p conformance` 0; the `pdf-archive` corpus walk and `pdf-transform`'s `archive_corpus` walk 0.
No public type changed, so the fuzz check is not owed. Launch is not owed either: the open path is
unchanged.

Left: Q1248's half of A03 (a claim above the target), and A06 (one pass/fail twin per untested
`Implemented` row).
