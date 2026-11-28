# 2325 — An accessibility audit: what binds the document's structure to what a screen reader is told

Round 2325, read-only, on main at `69ae222f4`. It follows each fact §14.7 to §14.9 lets a document
state, from `pdf-model` through `viewer_core::Query::AccessibilityTree` and `viewer-accessibility`'s
tree to the platform bridge and back as a request. It then asks what reaches a person who cannot
see the page, and when. The findings are in
[`2325-accessibility-audit/findings.json`](2325-accessibility-audit/findings.json), in 2038's schema
with a severity, a failing test and a fix group. There are 14: 4 high, 8 medium and 2 low. Nothing
was fixed, and no `cargo` command ran.

## Method

- **Read in the code, against `doc/md/`'s ISO 32000-2.** The clauses read in full were §14.8.2.5
  (both orders), §14.8.6 (namespaces, MathML), §14.9.3 (alternate descriptions), §14.9.6 and
  Table 366's `H`. The others were read at the rows the code cites.
- **The consumer side was read whole.** That is `viewer-accessibility` (`tree.rs`, `role.rs`,
  `bridge.rs`, `reading.rs`) and `viewer-core`'s `accessibility.rs` (`walk`, `gather`, `prune`,
  `finish`, `spoken`) and `viewer/accessibility.rs`. The producer side was read at the routes
  those call: `pdf-model`'s `Tree::mapped_role`, `elements_on_page`, `bounded_children`,
  `stated_on` and `speech`. Read too were the hosts' `attend` and `republishes` call sites in all
  three Rust windows, and the WinUI host's automation surface.
- **Earlier work not re-filed.** Review 2038's G017, G113 to G116 (fixed), 2314-T11 and 2317's
  bridge flag are not repeated here. `doc/todo/31` already lists the `MAX_NODES` cut as owed. Y05
  widens that entry to the three other cuts and says what the person is told; it does not file the
  entry again.

## What holds

| route | verdict |
|---|---|
| §14.7.3 role map and §14.8.6.2 namespaces | `Tree::mapped_role` follows `/RoleMap` and `RoleMapNS` transitively, stops at a circle, and keeps a foreign namespace's homonyms apart. All of §14.8.4's types and the PDF 1.7 namespace's eleven are mapped, each to the nearest AccessKit role. An unmapped type is published with a sentence naming which of four things went wrong. MathML is the exception (**Y12**). |
| §14.8.2.5 logical order | The walk descends only the page's subtree (§14.7.5.4's parent tree, then `/P`), keeps `/K` order including content interleaved with child elements (ADR 3013), and falls back to the whole-tree walk when the two chains disagree. That fallback goes unsaid (**Y05**). |
| §14.9.3 `/Alt`, §14.9.5 `/E`, §14.9.4 `/ActualText` | An element's `/Alt` or `/E` substitutes for it and stops its descendants' speech. A marked-content sequence's is applied through `speech`. `/ActualText` on an element is laid over its content by the interpreter (`stated_on`), so the caret and the voice both use it. The substitution also hides interactive descendants (**Y06**). A language change inside an element is dropped (**Y09**). |
| §14.9.2 `/Lang` | Element, inherited, catalog default, an annotation's own `/Lang`, an escape at the start of `/Alt`; an empty identifier is kept as "unknown" and shadows. |
| Artifacts | An `Artifact` element speaks nothing, and the filter removes it from the bus. An `/Artifact` marked-content sequence belongs to no element, so it reaches no node and no run. `Private` is withheld and its widgets are still offered. |
| Tables, lists | Headers, scope, `/Summary`, `/Short`, cell placement, continued lists as `FlowTo` and a sentence: thorough. |
| Forms | A `Form` element or an unreached widget is its §12.7.5 control, named by `/T`, else `/TU`, else the qualified name, with value, options, selection and toggled state. Read-only and required are missing (**Y10**). |
| Untagged and empty pages | Three different sentences (ADR 1393), widgets in tab order (ADR 1369). Links and other annotations are missing (**Y07**), and the page's text is withheld by decision (**Y14**, a question). |
| Reports and readback | A `Status` group says what was not drawn and what §9.10.2 could not name, in separate sentences. |
| AT-SPI bridge | No adapter before the first frame. `IsEnabled` gates it. Window focus is passed (ADR 1565). Three actions are declared and resolved to places; an undeclared request is printed. What goes wrong is *when* the tree is rebuilt (**Y01**, **Y04**) and that focus never leaves the root (**Y03**). |
| Other platforms | The Rust windows built for macOS and Windows print `Bridge::shortfall`. The WinUI host exposes nothing and prints nothing (**Y02**). |

## The findings, by weight

- **Y01 (high).** Scroll and zoom move every place in the tree, and nothing republishes it, so an
  assistive technology's click is sent to where an element *was*.
- **Y02 (high).** The WinUI host gives UI Automation no page at all, and unlike the Rust windows
  it does not say so.
- **Y03 (high).** Tab moves the input focus between annotations, and the tree's focus stays at
  its root. A field the keyboard reaches is never announced.
- **Y07 (high).** On an untagged page only widgets are published. No link can be found or followed
  by a screen reader in most of the documents that exist.
- Medium: Y04 (activation, commits and scripts do not republish), Y05 (four budget cuts unsaid),
  Y06 (`/Alt` hides a field or link below it), Y08 (§14.9.3's `/Contents` "shall" unread), Y09
  (a language change inside an element is dropped), Y10 (read-only and required not published),
  Y11 (`H` has no level, though Table 366 says it is derived from nesting), Y14 (untagged text
  withheld, Q1193).
- Low: Y12 (MathML described as a defect), Y13 (a link's target is not published).

## Fix groups, in the order to take them

1. **G1-what-moves-republishes** (Y01, Y03, Y04). One decision about *when* the tree is rebuilt
   and where its focus is, made from what the viewer reports changed rather than from a list of
   commands. It is in `viewer-accessibility`'s `reading.rs` and the three hosts' `attend`. Price a
   republish per scroll step before choosing.
2. **G2-every-interactive-thing-reached** (Y06, Y07, Y08, Y10, Y13). Everything a person can act on
   reaches the bus, named and with its state. This is `viewer-core`'s accessibility answer plus an
   ADR amending 1369.
3. **G6-windows-uia** (Y02). Print the shortfall in the WinUI host now; the automation peer is
   its own ADR.
4. **G5-the-cut-is-said** (Y05). A `cut` on `PageStructure`, across the protocol and the ABI, said in
   the status group.
5. **G4-what-is-spoken** (Y09, Y11, Y12). Language runs, the `H` level as a documented reading, and
   MathML.
6. **Q1193** (Y14), after the owner's answer.

## Not read

The confined protocol's and the ABI's encodings of `AccessibilityNode` were read only for whether
a field crosses. viewer-gtk's and viewer-qt's delegated controls were not checked for what their
toolkits tell AT-SPI on their own. Annex L was not read against the reader: it binds nesting in a
producer's file, and this reader publishes what it is given. §14.9.6's pronunciation hints were
not read against the code, because the clause makes processing them optional. `tests/tree.rs` and
the viewer-core accessibility tests were read only for the assertions named above. Nothing was run
on a bus.
