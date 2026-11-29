# 2378 — Attachments and portable collections, audited

A read-only round on main at `0554e750a`, worked in the worktree `pdf-viewer-audit4`. It built
nothing. It followed an embedded file from §7.11's specification to the reader's disk or to a tab
of its own. It covered `/UF` over `/F`, `/Params` and `/CheckSum`, `/RF`, `/AF` and
`/AFRelationship`, the collection's schema, sort, folders, `/D` and `/View`, GoToE through nested
embedded PDFs, the URI `ef` level, and the save. The review is
`doc/reviews/2378-attachments-and-collections-audit.md`. Its findings are in
`doc/reviews/2378-attachments-and-collections-audit/findings.json`: 12 findings, 3 high,
4 medium and 5 low.

- **A01.** The save is `std::fs::write`. It overwrites whatever has the name and follows a symlink.
  Two ZUGFeRD invoices in one folder leave one `factur-x.xml`. An attachment named like its
  container truncates the file being read.
- **A02.** A click on any annotation carrying `/AF` writes every file it names, up to 4096. A link
  counts.
- **A05.** A GoToE `/T` chain with a missing or unknown `/R`, or past 32 levels, is cut short.
  The action then lands in an intermediate document.
- **A03, A04, A06, A07.** Medium. A03: three hosts clean names three ways, and the default joins a
  raw name (a UNC root on Windows). A04: device names, NTFS streams, dotfiles and executables pass.
  A06: files are found by display name, so `/N`, `/D` and panel rows can take the wrong file.
  A07: a damaged decode is saved as whole.
- **A08 to A12.** Low: refusal wording, `/Size` unchecked, `/RF` left behind, `/Sort` arrays
  misaligned, and an embedded tab's save colliding with its container's.

One Sonnet subagent listed earlier attachment findings so that none was filed again. One owner
question was written, Q1342 (ask where to save, or write beside the document).

**Gates.** The brief made this round read-only, with no `cargo` command of any kind, because disk
is the machine's limit and the lane has no build directory. The round changed documentation only.
No gate ran (0 of 0).
