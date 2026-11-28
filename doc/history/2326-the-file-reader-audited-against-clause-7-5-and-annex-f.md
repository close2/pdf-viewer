# 2326 — The file reader audited against clause 7.5 and Annex F

A read-only round on main at `827062795`, built nothing; worked in the worktree `pdf-viewer-audit2`.
It audited `pdf-syntax`'s reading of a file's structure: cross-reference tables and streams,
hybrid files, the `/Prev` chain, object streams, the rebuild, incremental updates, linearisation,
and what the open reads before page one. The review is `doc/reviews/2326-reader-audit.md`, and its
findings are in `doc/reviews/2326-reader-audit/findings.json`: 15 findings, none high, 7 medium and
8 low.

- **The most serious** are F01, F03 and F08. In F01, the rebuild scan parses headers inside stream
  data, and the last copy of a number wins, so an uncompressed embedded PDF can replace the host's
  objects. In F03, a section whose trailer is unreadable or missing ends the `/Prev` walk as if the
  chain were complete, so the older objects are null rather than found by header. In F08, a rebuild
  prefers a top-level copy over an object stream's copy whatever their positions.
- **Object streams** (F04, F05): the object at an object stream's offset is never checked to be
  that stream, and four ways an object stream fails to open lose its members with nothing logged.
- **The repair channel** (F02, F07, F14): the parser repairs made while reading cross-reference
  streams and trailers are discarded, and duplicate entries in a section and bare-reference
  members are not said.
- **Principle 2** (F11): the open materialises every entry, and the gate's own note says the
  500-page claim does not hold of the open. `doc/todo/42` holds it open, and no review had filed it.
- **What holds**: §7.5.6's precedence, the hybrid search order, Table 18's defaults with Issue
  #500, §7.3.10's generations, the cycle and the cut chain, and Annex F declined by ADR 1225 with
  every linearisation dictionary read gated on `/L`.

Reviews 2136 and 2194 and reviews 2307 to 2325 were checked for overlap, and none of their findings
is filed again. Owner question Q1198 asks whether the viewer may show a signature's signed
revision (F13).

**Gates.** The brief made this round read-only, with no `cargo` command of any kind, because disk
is the machine's limit and the lane has no build directory. The round changed documentation only.
No gate ran (0 of 0).
