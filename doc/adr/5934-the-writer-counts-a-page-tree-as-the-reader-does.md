# 5934 — The writer counts a page tree's leaves as the reader does

Status: **accepted**. ISO 32000-2 §7.7.3.1, §7.7.3.2 (Table 30); ADRs 0860, 2981, 1496, 5646,
5679.

## Context

`pdf_transform::update::count_of` computes the `/Count` an edit writes where a node states none,
by `leaves_under`. That number is what `pdf_model`'s `count_leaves` will count if it disbelieves
the entry, so the two walks must give one answer. Round 2714 found three places where they did
not, and each was reproduced by a test before the change: a tree a hundred levels deep counted
no pages (the writer bounded depth by `MAX_ANCESTRY`, 64, the `/Parent` climb's bound, where the
reader's is 1024, ADR 2981); a kid naming a node above it was walked again until the depth bound,
counting 247 515 pages where the reader counts two (ADR 1496's path check); and a `/Kids` entry
written as a dictionary counted nothing, where the reader reads it as a page or a node.

## Decision

`leaves_under` reads a node exactly as `count_leaves` does: an entry is a node where it is a
reference, a dictionary or a stream; a kid that is the node itself or on the path above it is
stepped over; the bounds are the reader's `MAX_TREE_DEPTH` and `MAX_NODES_VISITED`, restated; and
every entry is charged to the budget in the reader's order.

**Restated, not shared.** `pdf_model`'s walk is private and records a repair on the document for
each cycle and bound it meets — the right behaviour for a reader reporting what it repaired, and
not something a writer computing one integer should leave in a document's log. Sharing it would
mean a public entry point with a switch for that; restating it is about sixty lines whose agreement
the three tests hold.
