# 2481 — The accessibility layer, audited as a screen-reader user meets it

Round 2481 was read-only. It audited main at `4c6add6e1` and worked in the worktree
`pdf-viewer-audit`. The brief asked how `viewer-accessibility` serves a person who cannot see the
page. It asked whether the tree follows §14.8's logical structure, honours §14.9's substitutions and
keeps artifacts out. It asked whether headings, lists, tables, links and fields reach the bus with
their roles and states, and whether an untagged page gets an honest fallback. It asked whether every
document string is made safe before it reaches the platform, and whether the tree is built lazily.
The findings are in
[`2481-accessibility-layer-audit/findings.json`](2481-accessibility-layer-audit/findings.json), in
2038's schema. There are 9 findings: 2 high, 5 medium and 2 low. Nothing was fixed, and no `cargo`
command ran.

## Method

- **The crate was read whole**: `lib.rs` (41 lines), `reading.rs` (331), `role.rs` (647),
  `tree.rs` (1505) and `bridge.rs` (756), every line.
- **The producer side was read at the routes the crate depends on.** In `viewer-core`'s
  `accessibility.rs` that was `AccessibilityNode`'s fields and their docs (lines 120-640 and
  770-840), the walk's language and `Private` handling (1240-1330), `finish`'s `annotation`
  (1940-1951) and `places` (2103-2134). Also read were `viewer/accessibility.rs`'s `accessibility`,
  `drawn_text` and `structure` (20-110 and 225-315), and `open/interpretation.rs`'s `stale` and
  `reinterpret`. In `pdf-model`, `accessibility.rs`'s module doc and `speech`'s rules, `readback.rs`'s
  `cut_replaced` and `push_replacement`, and `form::Choice` were read. In `pdf-syntax`, the
  `text_string` decoder was read.
- **The hosts were read where they call this crate**: `attend`, `speak` and `act` in viewer-gtk's
  and quorra's `access.rs`, and the call sites in viewer-qt's. The `Act::Click` test comment in
  `viewer-host/tests/host_mappings.rs` was also read.
- **The standard**: §14.9.3, §14.9.4 and §14.9.5 in full, Table 375's `Artifact` row and
  §14.8.2.2.1's sentences on artifacts in the tree. The other clauses were read at the rows the
  code cites.
- **The platform**: the vendored `accesskit_atspi_common` 0.19.1, `accesskit_unix` 0.22.1 and
  `zvariant` 5.13.1 were searched for a NUL or control-character filter, and zvariant's D-Bus
  `serialize_str` was read.
- **Earlier work not filed again.** None of 2325's fourteen findings is repeated. Y14 was answered
  by A1193 and has been built. These are visibly still open in the code read here: Y01 (stale
  places), Y03 (focus never leaves the root), Y04 (`Command::Activate` absent from `republishes`),
  Y06 (`/Alt` hides a field), Y07 (an untagged page offers no links), Y10 (read-only and required,
  which A1156's levels now also bind), Y11 (`H` level) and Y13 (no URL). Review 2229's
  B01 to B05, 2370's structure-writing findings, 2388-Y03 and Y04, 2396-I04 and 2473-W07 are not
  repeated either. A07 widens 2388-Y04 from the untagged case to every page and says so.

## What holds

| route | verdict |
|---|---|
| §14.8.2.5 logical order within a page | Elements are published parent-first in the answer's order. `in_k_order` places runs, a control's held value and child elements exactly where `/K` names them (ADR 3013). A page's text interface therefore crosses the page in logical order, not content-stream order. |
| §14.9.3, §14.9.5 substitution | An element whose `/Alt` or `/E` substitutes for it stops the walk of its descendants, in the tree and in a header cell's spoken name. `/ActualText` is one character of the caret line (ADR 2086), so the caret and the name agree on it. That holds with two exceptions, A04 and A08. |
| Roles | All 41 of §14.8.4's types and the PDF 1.7 namespace's eleven map to a role. Each loss is written in `role.rs`'s table. A filtered role with text becomes `Label` so that text is not lost. `TH` scope, `Hn` levels, `Sect` with `/T` as a region, and `Form` as the control its §12.7.5 field type is (password before multiline) all reach the bus. |
| Tables and lists | Header cells are spoken into each cell's description, most specific first, with `/Short` where stated. `/Summary` and list continuation are spoken, and continuation is also a `FlowTo` relation. |
| Fields | Text values as runs with glyph positions (ADR 1501), a password field's echo and never its characters, choice options with selection, and toggled state. Read-only, required and focus are 2325's Y10 and Y03, still open. |
| Untagged pages | One sentence naming which of four silences applies (ADR 1393), the page's text in page content or article order with that disclaimer (A1193, ADR 3993), and widgets in tab order. Nothing is invented over the text. A05 and A06 are the gaps. |
| Launch path | `Bridge::new` and the first `Reading::of` come after the first frame in all three windows. Nothing D-Bus is in front of page one. A07 is what happens after. |
| Requests | Three declared actions resolve to places on the published tree, and an undeclared one is printed by name. A03 is where a place is the wrong one. |

## The findings, by weight

- **A01 (high).** An `Artifact` element's descendants are published and spoken. Table 375's line
  numbers are read into the paragraph flow, because the platform filter lifts them into the parent.
- **A02 (high).** No document string is sanitised before the bus. A U+0000 from a UTF-16 text string
  or a `/ToUnicode` map reaches D-Bus, whose specification forbids it in a string. This likely
  costs the window its whole accessibility connection; a bus test proves or disproves that.
- **A03 (medium).** A click on a `Link` or `Form` goes to the centre of the element's whole place.
  It can miss a wrapped link's quadrilaterals, a link split over two annotations, or the widget
  beside a `Form`'s caption.
- **A04 (medium).** An `/ActualText` longer than 255 bytes is dropped from the text interface,
  silently.
- **A05 (medium).** A tagged document's page that its structure does not reach offers no text.
  Q1675 asks whether A1193 extends to it.
- **A06 (medium).** Untagged text carries no language, though the catalog states one.
- **A07 (medium).** The tree is gathered and built on every page change with no assistive technology
  attached. The "free" in `publish`'s doc and ADR 0214 no longer holds. Measure first.
- **Low**: A08 (`AccessibilityNode::lines`' doc contradicts ADR 2086), A09 (corpus counts in two
  module comments).

## Fix groups, in the order to take them

1. **G2-every-string-safe-for-the-bus** (A02). One boundary function and a bus test. It is small,
   and it is the only finding where one file can take the whole bridge away.
2. **G1-what-is-spoken-is-the-content** (A01, A04, A06). The `Artifact` subtree withheld in
   `viewer-core`'s walk, over-long replacements split, and the catalog language on untagged text.
3. **G3-a-click-lands-on-the-annotation** (A03). Carry the named annotation's own region and
   click inside it.
4. **G5-built-when-listened-to** (A07). `turn_path` with and without the gathering first. Then
   build on attendance, together with 2388-Y04.
5. **G4-the-unreached-page** (A05), after A1675.
6. **G6-comments-say-what-is** (A08, A09).

## Not read

- Annex L was not read against the reader. It binds the nesting a producer writes, and this layer
  publishes what it is given; 2325 left it for the same reason.
- `viewer-core`'s `walk`, `gather` and `prune` were read only at the lines named above. 2325 read
  them whole.
- `read_ahead.rs` was not read. Whether a page answered `Unread` on one build is published again
  once it is interpreted was not settled. The hosts republish only on a `Showing` change or a
  listed command, so it may not be.
- Whether a click outside the viewport is carried out (A03's last sentence) was not traced through
  `viewer_host::clicked`.
- The WinUI host (2325-Y02) and the toolkits' own delegated controls were not read. The tests in
  `tests/tree.rs` were not read.
- Nothing was run on a bus. A02's consequence and A07's cost are stated as the first test or
  measurement a fix round takes.
