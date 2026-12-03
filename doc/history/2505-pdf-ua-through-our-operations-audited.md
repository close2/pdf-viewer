# 2505 — Every operation of ours, audited for what it does to a PDF/UA document

A read-only round on main at `2c65b786d`, worked in the worktree `pdf-viewer-lane3`. It built
nothing. It is step 1 of `doc/todo/81`: every verb of `quorra-transform`, `update`, the viewer's
save and fresh copy, and the archive conversion, each read against ISO 14289-1 and -2 and the todo's
section 2 checklist. The review is `doc/reviews/2505-pdf-ua-through-our-operations-audit.md`. Its
findings are in `doc/reviews/2505-pdf-ua-through-our-operations-audit/findings.json`: 14 findings,
9 high, 3 medium and 2 low.

- **P01.** No crate reads or writes `pdfuaid`. The rewriting verbs therefore always drop the claim,
  and every other writer always keeps it, whatever it did to the document.
- **P02 to P06.** In-place writers that keep a false claim: added annotations outside the tree
  (viewer save, `attachments --to-page`), no `/Desc` from `attachments --attach`, `dc:title`
  removed by `SetInformation`, and inserted pages' marked content outside the tree.
- **P07, P08.** Redaction: the `/RO` overlay is not an artifact, and a Figure keeps no description.
- **P09, P10.** Archive: the photographed page is untagged while `pdfuaid` crosses, and removed
  annotations leave their `OBJR`s.
- **P11 to P14.** `split`, `merge` and `pages` drop the packet even for a rotation, and the loss is
  not named as PDF/UA. Also: first-wins `/Lang`, mixed heading styles, a duplicate page's MCIDs.

veraPDF's ua1 and ua2 profiles were run on two passing files from veraPDF's corpus and on what the
post-merge build made of them. The result is evidence only: a rotation fails only 7.1 test 8,
`--to-page` fails 7.18.1, `--attach` fails 8.14.1, and `optimize` passes. PDF/UA samples
(veraPDF corpus and the PDF Association's techniques files, CC BY 4.0) are on the scratch disk and
are not committed. Two Sonnet subagents were used: one read the archive conversion, and one found
and fetched the samples. Owner questions are Q1766 (the reference suite) and Q1767 (a redacted
Figure). The fix order puts the identification seam before `merge` and `split`, against todo 81's
"merge and split first", and the review says why. Todo 81's status line was updated.

**Gates.** The brief made this round read-only, with no `cargo` command of any kind, because disk
is the machine's limit and the lane has no build directory. The round changed documentation only.
No gate ran (0 of 0).
