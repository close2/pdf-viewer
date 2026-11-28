# 2340 — What a reader does with an open document, audited

A read-only round over main at `32d903836`, worked in the worktree `pdf-viewer-audit6`. It read
`viewer-core`'s navigation against ISO 32000-2 §12.3.2.2 (Table 149), §12.4.2 (Table 161), Table
147 and Table 29. It also read the copy, the search and the history beside §9.10, §14.8.2.3 and
§14.8.2.5, and the URI action's base and `/IsMap` (§12.6.4.8, Table 210 and Table 211). The findings
are in [`2340-reader-operations-audit/findings.json`](2340-reader-operations-audit/findings.json),
in review 2038's schema: **6 findings, none high, 3 medium and 3 low**. Nothing was built and
nothing was fixed.

Reviews 2307 to 2336 were checked for overlap, and nothing here is filed twice. Review 2316 holds
Launch and the link levels, review 2325 keyboard focus and the `Link` node's URL, and review 2331
`/ToUnicode`.

## Method

Table 149, Table 161, Table 147 and Table 29 were read from `doc/md/`. Then `open/destinations.rs`,
`open/magnification.rs` and `layout.rs` were read whole, and `viewer/outcomes.rs`' jump,
`history.rs` and `viewer/history.rs`, `select.rs`' copy and search folding,
`viewer/editing.rs`' logical selection, `pdf-model`'s `destination.rs`, `page_label.rs` and
`action.rs`' `Uri`, and `viewer-host/src/policy.rs`' `resolve_uri` were read by range. A Sonnet
census traced each Table 147 entry and each Table 29 value through the six hosts. ADRs 0162, 2814
and 2964 were read where they decide a point.

## What holds

- **Table 149's eight forms are read exactly**, nulls included, and zoom 0 is read as null. /FitR
  needs all four numbers, and its rectangle is normalised after the page transform. /Fit, /FitB and
  /FitR centre in the axis the smaller factor leaves (EC3 and pdf-issues #536). A null `left` or
  `top` keeps the user-space coordinate across the turn (ADR 2814).
- **Page labels**: the five styles, the prefix, `/St` with its default of 1 recorded as a repair,
  the empty label as a label, subtractive roman numerals, and letters that repeat instead of
  carrying, all per Table 161. `index_of` inverts `label`.
- **Viewer preferences** reach every native host. `/DisplayDocTitle` reads XMP `dc:title` first.
  The deliberate departures are written down at their sites: `/HideMenubar` is not obeyed because
  the menu holds the reader's own restriction levels, GTK 4 cannot centre a window, and
  `/Direction` does not rearrange a two-page row (`layout.rs`' module comment).
- **Copy** is offered in two orders, the structure's logical order (§14.8.2.5) and content order.
  Artifacts are left out, and the soft hyphen is undone only after U+00AD. **Search** folds
  presentation-form ligatures, canonical decomposition and case. It skips a soft hyphen and its
  break, and leaves a hard hyphen alone (NOTE 1), as a documented choice (ADR 1100).
- **URIs**: Table 211's `/Base`, then the document's own location (RFC 3986 §5; ADR 1079).
  `/IsMap` offsets are taken from the upper-left corner, as EXAMPLE 1 states.
- **History** records jumps and not steps, with two bounded stacks (ADR 2805). Presentation turns
  are not recorded.

## Fix groups

**G1 — destinations land on the stated point (O01, O02, O05, O06).** The most consequential is
O01. In every two-page layout, the scroll a destination sets is measured from its own page's left
edge, while the layout reads it from the row's. A link to the right-hand page of a spread lands on
the left-hand page whenever the spread is wider than the window. O02: /FitBH and /FitBV fit the
bounding box but leave it where the previous view's free axis puts it. O05 keeps a null zoom as a
fit mode, not a factor. O06 mixes two spaces in a fallback.

**G2 — two-page layouts (O04).** A page alone in a row is centred, not placed on the side that
Table 29 names.

**G3 — page-label budget (O03).** A conforming `/St` makes `letters` build a string of 165 million
characters for each label that is asked for.

## Suggested order

G1 first (O01, then O02), then G3, then G2. O01 and O04 touch the same row arithmetic, so one fix
round may take both.

## Not read

Keyboard access beyond review 2325's findings. The GTK and Qt C++ widget code (the Qt chrome flags
were inferred from the Rust bridge's comments). §9.10's ToUnicode resolution itself (review 2331).
The `Launch` restriction path (review 2316). Article threads, find across pages' ordering, and
`fragments.rs` (Annex O).
