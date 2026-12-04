# 2520 — Redaction prunes the structure it emptied, and keeps a PDF/UA document PDF/UA

2026-12-03, worked in the worktree `pdf-viewer-lane3`, on main at `0d0f4d26c`. The round built
review 2505's fix group G4-redaction (P07, P08) on the owner's `doc/questions/A1767`, for
`doc/todo/81`. A failing test came first for each step; all three failed on main's sources.

- ADR 4429: the content walk counts each mark a sequence made and each the removal took whole
  (every glyph, a path no piece of which survives the cut, an image a region holds). A sequence of
  the page's own content emptied that way is written as `/Artifact BMC`, or in a 2.0 file as
  `/Artifact <</Type /Pagination /Subtype /Redaction>> BDC`. The structure walk redaction already
  makes takes the content items naming it, and annotations it removed, out of each `/K`. It prunes
  an element left empty upward, unless it states an `/ID`, and writes a pruned object as null.
- ADR 4430 (A1767): a `Figure` or `Formula` taken in part loses `/Alt` and `/ActualText` as
  before, and the claim goes as `Unshown::FigureUndescribed`, named with ISO 14289-1 7.3 and 7.7.
- ADR 4431 (P07): the `/RO` overlay is drawn inside that artifact sequence in a tagged document.
- What is still unshown: an element split for a form's copies keeps `RedactedContentUnreconciled`.

**The gate.** `tests/pdf_ua_claim.rs` adds rows "redact of a Figure taken whole" (keeps both parts)
and "taken in part" (removes, named), and the text row now keeps the claim. It also adds the three
step tests. `redaction_leaves_no_trace.rs`: two tests' direct spans now state an `/ID`, since an
emptied span without one is pruned, and a new test covers the direct element pruned.

**Evidence** (veraPDF 1.30 and pikepdf, outside the tree, never committed). All 9 PDF/UA
Reference Suite v1.1 files pass ua1. A `/Redact` was added on the first `Figure` with a `/BBox`,
whole and in part (7 files each), and on 120 by 20 points mid-page 1 (9 files). Of the 23 outputs,
15 kept the claim and pass ua1, and 8 removed it (7 partial, 1 whose image passes the box) and
fail ua1, as the settlement says. Each whole case pruned one `Figure` but the scanned one. The
195 veraPDF-corpus PDF/UA `pass` files, marked the same way, gave 219 outputs: 203 kept the
claim, and 201 of those pass their part. The other 2 fail 7.21.4.1-1 on a font whose `TJ` now
shows no glyph, which part 1 does not count as used ("at least one of its glyphs is referenced").
The 16 that removed it (`Figure` in part) fail, as said.

No ledger row changed status. §12.5.6.23, §14.7.5.4 and §14.8.2.2.2 name the new code and tests.

**Gates.** fmt 0; clippy `-D warnings --all-targets` over pdf-model, pdf-transform and viewer-core
0; nextest of the three `--lib --bins --tests` 0 (5648 passed; the manifest expects no failure);
rustdoc `-D warnings --document-private-items` of pdf-model and pdf-transform 0; `fuzz` `cargo
check --bins` 0; `cargo test -p conformance --no-fail-fast` 0 after `git add -N`, its first run
having failed only on this record's missing gates paragraph.
