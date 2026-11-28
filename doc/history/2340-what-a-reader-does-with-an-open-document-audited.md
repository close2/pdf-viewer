# 2340 — What a reader does with an open document, audited

A read-only round on main at `32d903836` that built nothing, worked in the worktree
`pdf-viewer-audit6`. It audited destinations, page labels, viewer preferences, page layouts, copy,
search, URI links and history against ISO 32000-2 Table 149, Table 161, Table 147, Table 29,
§9.10, §14.8.2 and §12.6.4.8. The review is `doc/reviews/2340-reader-operations-audit.md`, and its
findings are in `doc/reviews/2340-reader-operations-audit/findings.json`: 6 findings, none high, 3
medium and 3 low.

- **O01.** In a two-page layout, a destination on the right-hand page lands on the left-hand one.
- **O02.** /FitBH and /FitBV leave part of the bounding box outside the window.
- **O03.** A page label's letters and roman numerals are unbounded under a large `/St`.
- **O04 to O06.** A lone page in a two-page row is centred, a null zoom is kept as a mode, and a
  fallback corner mixes two spaces.
- **What holds.** Table 149 is parsed exactly, and the null coordinates are retained. Table 161's
  styles are correct. Every preference that no host obeys is a documented choice. Copy has a
  logical order, and search handles soft hyphens and ligatures.

Reviews 2307 to 2336 were checked for overlap, and nothing was filed twice. No owner question was
needed.

**Gates.** The brief made this round read-only, with no `cargo` command of any kind, because disk
is the machine's limit and the lane has no build directory. The round changed documentation only.
No gate ran (0 of 0).
