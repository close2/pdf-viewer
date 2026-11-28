# 2326 — The file reader audited against clause 7.5, Annex F and principle 2

A read-only round over main at `827062795`; worked in the worktree `pdf-viewer-audit2`. It read
`pdf-syntax`'s reading of a file's structure against ISO 32000-2 §7.5.1 to §7.5.8, §7.3.8 and
§7.3.10, and Annex F. It also read it against principle 2's incremental-parsing rule and ADR 3477's
one repair channel. The questions were: where the cross-reference information comes from, what a
rebuild scans and keeps, which revision of an object a reader sees, what a linearised file buys,
and what the open reads before page one. The findings are in
[`2326-reader-audit/findings.json`](2326-reader-audit/findings.json), in review 2038's schema with a
severity, a failing test and a fix group: **15 findings, none high, 7 medium, 8 low**. Nothing
was built and nothing was fixed.

Earlier work on the same code was checked so that none of it is filed again: review 2136 (the
specification audit of §7.5 and §7.3.10), review 2194's inventory of silent repairs (rows S014 to
S129), and reviews 2307 to 2325. Where a finding sits beside one of theirs, it says how it differs.

## Method

The standard was read first: §7.5 whole from `doc/md/`, Table 15 to Table 19, §7.3.10, and Annex
F §F.1 to §F.3. Then `xref.rs` (the section readers, `fill`, `lay_over`, `rebuild`, the scans),
`document.rs`'s open, `document/objects.rs`, `document/repair.rs`, `document/object_streams.rs`,
`document/parsing.rs` and `linearize.rs`'s recogniser were read by range. For each point in the
brief, the code's answer was set beside the clause. Every repair site was compared with
`repair.rs`'s class list. ADRs 1225, 2346, 2526 and 3477 were read where they decide a point, so
that a decision already argued is not refiled as a defect.

## What holds

- **§7.5.6's precedence is right for a chain that reads.** Sections are filed newest first, and a
  free entry deletes an older in-use entry in one sorted pass, so a deletion is not undone by an
  older section (`fill`, ADR 3257). A hybrid section's `/XRefStm` is read between the table and its
  `/Prev`, which is §7.5.8.4's search order. The hybrid stream's own `/Prev` is not followed, and
  Table 17 calls it meaningless there.
- **Table 18 is read as printed and as corrected.** A `/W` element of zero takes its default. The
  type 1 offset has no default (Errata Collection 3, Issue #500). An unknown type reads as null and
  hides older entries. Fields wider than a `u64` are clamped. The `/W [1 2 0]` type 2 index is read
  as zero, and that choice is documented with its witnesses.
- **Generations follow §7.3.10.** An object's generation is the one its own header states. A
  compressed object is generation 0. A reference at another generation is null.
- **`/Prev` cycles, offsets past the end and the section cap all end the walk with
  `XREF_CHAIN_CUT`.** A `/Prev` naming bytes that are no section sends the numbers below `/Size` to
  their own headers (ADR 2526).
- **Wrong `/Length`, a missing `endobj` and a missing `endstream` are typed repairs** where an
  object is read through `Document::parse_at`. A disproved offset is found by its header and logged
  as `XREF_OFFSET_SEARCHED`. Every logged class reaches the person once per document
  (`viewer-core/src/notes.rs:601`).
- **The trailer merge is right for `/Root`, `/Info`, `/ID` and `/Encrypt` on a chain that reads.**
  The newest statement of each wins. The update writer restates the file's entries and drops the
  section's own (`write.rs:817`).
- **Annex F is declined by decision, not by omission.** ADR 1225 measured the price and declined
  §6.3.2.1's `should`. Hint tables are not read. The only readers of the linearisation dictionary
  are `linearize::state` and `stated_page_count`, both gated on Table F.1's `/L`. So a dictionary
  that lies in `/O`, `/E` or `/H` changes nothing this reader draws, and one that lies in `/L` is
  treated as ordinary, as Table F.1 requires. Page one is read through the main table, not the
  first-page section alone.
- **Revisions can be opened.** `Document::as_of` substitutes an earlier table. `pdf-signature` opens
  a signed revision as a prefix and compares it.

## Findings, by fix group

**G1 — the rebuild scan (F01, F09).** The scan parses candidate headers inside streams that already
parsed, and the last one in the file wins. A rebuilt file that carries an uncompressed PDF as an
attachment can therefore read the attachment's catalog and pages as its own (F01). ADR 1066 named
this hazard for the FDF writer and avoided it there. The fix is in the scan: skip the extent of a
stream whose `/Length` agreed with its `endstream`. The rebuilt trailer is the last classic
`trailer`, and the cross-reference stream dictionaries are consulted only when that trailer lacks
`/Root`. A classic file updated with cross-reference streams is therefore rebuilt with its oldest
trailer (F09).

**G4 — object streams (F04, F08).** `load` refuses an object whose header names another number;
`expand_object_stream` takes whatever is at the object stream's offset (F04). In a rebuild, a
top-level copy of a number beats every object stream's copy, on a §7.5.7 sentence that governs
deleted numbers, not replaced ones. File position decides both cases, as it already does for two
headers (F08).

**G2 — the `/Prev` chain and the trailer (F03, F10, F12, F15).** The most consequential is F03.
A section whose trailer did not parse, or whose `trailer` keyword is missing, ends the walk as if
the chain were complete. The missing keyword makes the reader borrow the next update's trailer,
whose `/Prev` loops back. Either way the older sections' objects are null instead of being found by
header, so ADR 2526's recovery is never reached. The other three are smaller: trailer entries
inherited without a log, a hybrid stream's own keys leaking into a revision's trailer (F10), the
revision walk ignoring the far header (F12), and `/XRefStm` honoured on a stream section (F15).

**G3 — the repair channel (F02, F05, F14).** The parser and lexer repairs made while reading
cross-reference streams and trailers are discarded. `xref.rs` never calls `.repairs()` on them
(F02). A compressed object whose object stream cannot be opened is null with nothing logged (F05).
This differs from 2194's S053, which was a refused decode and is now logged. A compressed member
that is a bare reference is followed silently (F14).

**G5 — subsections and `/Index` (F06, F07).** An `/Index` pair with an unrepresentable first number
is skipped without advancing the record cursor, which misreads every later subsection (F06). Two
entries for one number in one section are resolved silently (F07).

**G6 — a lazy cross-reference index (F11).** `Document::open` materialises every entry of every
section. The launch gate's own `why` line says the 500-page claim does not hold of the open, and
`doc/todo/42` keeps the design open. §7.5.4 NOTE 1 and Table 17's fixed-width records both allow a
lookup that touches only the entries page one needs. This is a measurement first: the finding names
it.

**G7 — the viewer (F13), after Q1198.** The signed revision can be opened and compared but not
seen.

## Suggested order

G1, G4, G2, G3, G5, G6, G7. G1 and G4 put another object's value under a number. G2's F03 loses
objects that a recovery already in the tree would find. G3 and G5 are what ADR 3477's closing gate
will need. G6 is a design round with a measurement first. G7 waits for the owner.

## Not read

The page-tree walk to page one (`pdf-model`'s `Pages`) and the viewer's open beyond
`Document::open`. Review 2309 covered the launch path above the reader. Encryption's own clauses
(§7.6) were not read, beyond the cross-reference stream's exemption. Annex G (informative) and
§F.4's hint table layouts were not read, since nothing reads them. `realigned`'s witness logic and
the `FileBytes` window growth were read only for their cost.
