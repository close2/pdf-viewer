# 2327 — The page-turn path audited against principle 2

A read-only round on main at `827062795`. It built nothing, and worked in the worktree
`pdf-viewer-audit3`. It audited the path a page turn takes, from interpretation to present, for
wasted or unmeasured work, against `CLAUDE.md` principle 2 and the rule that an optimisation carries
a benchmark and a comment. The review is `doc/reviews/2327-hot-path-audit.md`, and its findings are
in `doc/reviews/2327-hot-path-audit/findings.json`: 12 findings, 3 high, 4 medium and 5 low.

- **What holds**: the caches that exist are bounded and argued, including the font cache, the
  device's resource caches and the glyph atlas. The per-pixel CPU passes do not allocate. raster-gpu
  starts threads per frame on purpose and counts them. In-page memoisation is measured throughout.
- **The most serious**:
  - **H01**: decoded images live one interpretation, so an image shared by several pages is decoded
    and uploaded again on every page and on every turn back.
  - **H02**: ICC profiles are parsed per page, the output intent's with no memo at all, so every
    PDF/A page pays one parse.
  - **H05**: raster-gpu's pipeline store compiles under its one lock, so a frame or a present waits
    for an unrelated warm-up compile.
- **The rest**: functions are parsed per use (H03). A turn back interprets again (H04). A
  compute-lane frame waits inside submit (H06). Per-frame device objects are unpriced (H07). The
  knockout group makes three surface-sized pixmaps per element (H08). A form XObject is tokenised
  per Do (H09). The folding stroker allocates twice per join (H10). Six parallel sites have no
  floor (H11). One reason is written twice (H12).
- **One owner question**: Q1203 (may the viewer interpret the next page while idle).

Four censuses were delegated to Sonnet subagents. Every site filed was re-read here. Nothing in
reviews 2307 to 2325 is re-filed. 2312-A14's two sites and 2309-P10's driver cache are cited where
they bear on a finding, not repeated.

**Gates.** The brief made this round read-only, with no `cargo` command of any kind, because disk is
the machine's limit and the lane has no build directory. The round changed documentation only: one
review, its findings, one question and this record. No gate ran (0 of 0).
