# Review 2497 — the document structures the host reads, audited for what a hostile document can make them do

2026-12-03. A read-only audit of what the viewer process reads beyond page one's content:

- the page tree and its inheritance;
- page labels and named pages;
- outlines and destinations;
- action `/Next` chains;
- article threads;
- the structure tree that accessibility, tab order and logical text extraction read;
- `viewer-core`'s find, and the paths that walk all of these.

It audits main at `334dcfc66`, and was worked in the worktree `pdf-viewer-audit`. Nothing was
built or run. Each finding is evidence from reading the code, and each names the failing test a fix
round writes first.

Findings:
[`2497-host-document-structures-hostile-document-audit/findings.json`](2497-host-document-structures-hostile-document-audit/findings.json),
`2497-D01` to `D11`: 6 high, 4 medium, 1 low.

## The question

CLAUDE.md principle 3 asks for explicit memory and time budgets against pathological content.
Principle 2 adds no full page-tree walk unless page one needs it. This review reads the host's
structure readers the way a hostile document would. It asks:

- is the page tree walked with depth bounds and cycle detection?
- is `/Count` trusted anywhere it decides an allocation?
- is page one reached without walking the whole tree?
- are outlines, number and name trees, `/Next` chains, threads and beads bounded and
  cycle-safe?
- is the structure tree (`/K`, `/Pg`, role maps, attribute classes) bounded and walked once?
- is find bounded per page and stoppable?

Reviews 2490 to 2496 supply the trap: a budget that charges only one part of what it holds. Here
every walk the brief names has a bound, and the bound counts the wrong thing:

- **elements entered, not entries copied.** The structure walk (D02) deep-copies every child
  before it asks whether the child was seen. Structure destinations (D01) count depth and nothing
  else.
- **/Kids nodes, not leaf arrays.** Name and number trees (D05) keep a visited set over /Kids,
  while the /Nums and /Names arrays that a reference can share go unrecorded.
- **items, not bytes.** Outline titles and thread titles (D06), and an action's arrays (D07),
  are counted and never measured.
- **per call, not per document.** `Pages` (D03), the structure walk (D09) and a role map (D08)
  are rebuilt for every question, so each bounded call is multiplied by however many times the
  host asks.

## What was read

**Read here, at the lines each finding cites:**

- `page.rs`:
  - the module comment;
  - MAX_TREE_DEPTH and MAX_NODES_VISITED;
  - `Walk` and its cycle test on the path;
  - `Pages::new`, `get` (both branches), `every`, `index_of` and `indices`;
  - `scan_for_pages`, `count_leaves`, `reaches_a_page` and `find_leaf`.
- `outline.rs`: `read`, `level`, `read_item`, `section_at` and `section_at_with`.
- `destination.rs`: `read_within`, `named`, `page_index`, `page_index_with`, `resolve`,
  `structure_element_page` and `structure_page`.
- `page_label.rs`: `read`, `passes_a_bound`, `label`, `index_of`, `start` and `prefix`.
- `named_page.rs`: `read` and `disagreements`.
- `action.rs`: `for_page`, `read`, `Walk::push`, `one`, `set_ocg_state`, `hide` and
  `reset_form`.
- `article.rs`: `read`, `next`, `locate`, `beads_on_page`, `page_array_agrees` and
  `read_thread`.
- `structure.rs`: the four bounds, `Tree::of`, `children`, `child`, `walk` and
  `bounded_children`; `logical.rs` whole; `owners.rs`'s `elements_on_page`,
  `unkeyed_widget_owners` and `search_owners`; `roles.rs`'s `walk_role_map`; and
  `attributes.rs`'s `inherited_attribute`.
- `tab_order.rs`: `structure`.
- `pdf-syntax`'s `tree.rs`: `descend`, `collect` and `name_entries`.
- `viewer-core`:
  - `search.rs` whole, and `select::find`;
  - `open/deferred.rs`;
  - `Open::around_shared` and `Preparation::run`;
  - `Open::page`;
  - `announce_page_reading`, `play_transition`, `prepared` and the layout's page arrival;
  - the thumbnail query, `page_object`, `logical_selection`, and `accessibility::nodes`, `gather`
    and `walk`;
  - the list of `Pages::new` sites.

**Two Sonnet passes.** This round's scratch holds the full lists:

- a census of prior findings over every review's `findings.json`, keyed on these files and
  subjects. Its calibration question named 2491-Q05 and Q06 for `/Order` and `/VE`, which is
  correct.
- a census of reference-following walks, input-sized allocations and nested loops across the
  files the brief names. Its calibration question asked where `page.rs` walks `/Kids` and whether
  it keeps a visited set. It answered correctly: the walk keeps a path set, not a visited set, so a
  DAG is walked twice under the visit bound. Its top ten were re-read here:
  - `structure_page` became D01;
  - the per-page tree walk and tab order became D09;
  - the children-per-element cost became D02;
  - the unchecked `reached` became part of D02;
  - `every` became D10;
  - the tree's missing total became D05;
  - the `/Parent` loop became D04;
  - the role map became D08.

  Its table-header lead (`headers`, `search` under MAX_TABLE_GRID) was not re-read and is not
  filed. Its `reset_form` and FDF-template leads are 2496's layer and were not filed.

**Not read:**

- `collection.rs` past the census (2496 read `folders` and found it bounded);
- `navigation.rs` past the census (MAX_NODES 4096 and a seen list);
- `link.rs`, `fragment.rs`, `thumbnail.rs` and `view/pages.rs` past the census;
- `attachment/` and `media/` (2471-M06, 2395-F01 and 2467 cover the attachment listing and rich
  media);
- `structure.rs`'s tables, lists and rectangles;
- `viewer-core`'s `query.rs` and `readback.rs` past their bounds;
- the rest of `accessibility.rs` past `walk` (2325, 2388 and 2481 audited it).

## What holds

- **The page tree's own walks.** Every walk carries a depth bound (1024) and a visit bound (2^20).
  A cycle is caught by the path set, and the visit bound catches a DAG. `get` skips subtrees by
  `/Count` only where the count does not overshoot. Page one is one descent where the root's
  `/Count` is believed and the tree is honest.
- **`/Count` and the host's allocations.** The host sizes no allocation from `/Count`. A lying
  count makes phantom page indices whose `get` returns `None` after a bounded walk. `every` is the
  exception (D10).
- **Outline chains.** A visited set over the whole outline, MAX_DEPTH 32 and MAX_ITEMS 65 536.
  The outline is read off the open path, behind a `OnceLock` or the host's `Preparation`.
- **Action `/Next` chains.** A path set, MAX_ACTIONS 256 and MAX_VISITS 1024. Both the array and
  the dictionary forms are covered.
- **Article threads and beads.** One visited set over the document's beads, MAX_BEADS 65 536 and
  MAX_THREADS 1024.
- **Name-tree lookups.** Depth 64 and a visited set (2490 read them as well).
- **Find.** `Searching::step` reads one page per step, the host pumps it and can stop it, and the
  interpreter's budgets bound each page. `select::find` is linear in the page's text for each
  needle position, and is fuzzed.

## The findings, by what a hostile file buys

**Before page one** (D01, D04, D05):

- the catalog's `/OpenAction` naming a structure element runs a walk with no visited set, 16^8
  visits from a few kilobytes;
- a recovered page whose `/Parent` is itself is copied 2048 times on its first `get`;
- the page-label number tree, read at open, expands one shared `/Nums` array once per leaf.

**On every page change** (D02, D03, D08, D09, D11):

- the structure walk copies every child before its seen test, 160 GiB from about 1 MB;
- `Pages` is rebuilt per question, so a file whose tree leads nowhere pays a scan of every
  object for every page arriving and every thumbnail;
- the role map is copied up to 64 times per element;
- tab order walks the whole tree per page, and is quadratic in annotations;
- the outline's section caption resolves every item's destination again.

**On first use of a panel** (D06): one 1 MiB string named as 65 536 outline titles decodes to
64 GiB, and the thread list reads one thread 1024 times.

**On page open or on a conversion** (D07, D10): a page-open action chain copies one shared array
256 times, and `Pages::every` trusts `/Count` for an archive conversion's page loop.

## Fix groups, in order

1. **G0-structure-walks** (D01, D02, D08, D09).
   - Each child carries its reference, and the walk resolves it only after the seen test.
   - One budget per walk, charged per entry.
   - A visited set in `structure_page` and in `viewer-core`'s accessibility `walk`.
   - The role map resolved once per `Tree`.
   - One walk of the tree per document, indexed by page.
2. **G1-page-tree** (D03, D04, D10).
   - `Pages` kept per document.
   - `/Parent` followed with a visited set.
   - `every` falls back to one recording walk.
3. **G2-shared-entries** (D05, D06).
   - A total allowance and a leaf-array visited set in `tree.rs`'s `collect`.
   - A byte allowance on decoded titles and labels, with a typed cut.
4. **G3-per-turn** (D07, D11).
   - An allowance threaded through the action chain's entries.
   - Outline items' pages resolved once.

Each group's first test goes in a new `crates/pdf-model/tests/hostile_structures.rs` (or
`hostile_pages.rs` for G1), under a counting global allocator and a processor-time bound, beside
2495's `hostile_functions.rs`. D03's and D11's first tests are in `viewer-core`, because what they
measure is the host's call pattern.

## Not re-filed

These are adjacent and already filed:

- 2309-P09, the cost of a valid page-label tree at open;
- 2309-P06, the panel lists taken before page one;
- 2340-O03 and 2387-Y11, the page-label numerals and their repair;
- 2471-M06, the attachment listing's cap applied after the walk;
- 2490-N09, `Document::get`'s deep copy as the per-step cost every finding here multiplies;
- 2491-Q05 and Q06, optional content's `/Order` and `/VE`;
- 2496-B01 to B15, the field tree, popups and collections;
- 2325-Y05, 2388-Y04 and 2481-A01 to A09, the accessibility answer's cuts, its untagged text and
  its rebuild on every page change;
- 2375-F11 and F12, tab order's choices;
- 2395-F16, the broker's page count;
- 2197-B01, B02 and D01, outline destinations' readings;
- 2378-A05, GoToE's chain.

## Questions

None. §7.7.3, §7.9.6, §7.9.7, §12.3, §12.6 and §14.7 state no number at any of these sites, so
each bound is a work bound under principle 3. A bound that cuts a walk is a resource bound to be
reported. It is not a reading that the file is malformed.
