# 2318 — An audit of XFA's static half and the new merge against XFA 3.3 and Annex K

Round 2318, read-only, on main at `6485f55b4`. It reads the code that answers ISO 32000-2 Annex K and
XFA 3.3 against both texts: the resource reader, the static half's binding and writer, its
validations and events, round 2304's merge (ADR 3917), and the XML reader's budgets. XFA 3.3 is
cited and paraphrased here and never quoted, per RFC 0011's preamble. The findings are in
[`2318-xfa-audit/findings.json`](2318-xfa-audit/findings.json), in 2038's schema with a severity, a
failing test and a fix group: 18 findings, none high, 8 medium and 10 low. Nothing was fixed, and no `cargo` command ran.

## Method

- **Evidence is by reading** both the code and the text. The page cited is XFA 3.3's printed page.
- **Three Sonnet subagents did mechanical work.** One ran a census of the pdf.js corpus's XFA
  packets, one compared the picture-clause code with the picture chapter, and one compared the
  validations and events with chapter 10 and page 1340. Every item that became a finding was
  re-read here against both sides. The items not taken are listed below with the reason.
- **The corpus is small for this subject.** Seven files under `doc/` hold an XFA template. One is
  the specification itself, which leaves six forms. None of them reaches X03, X04, X07 or X08's
  first half. Those findings rest on the text, and their `source` fields say so, because "the
  corpus is not what counts" (A865).

## Annex K, requirement by requirement

| requirement | where it is answered | verdict |
|---|---|---|
| K.1: a processor that supports XFA forms tells the user they are interacting with one | `viewer_core::notes::xfa_form`, said once in the report (ADR 1932) | Holds. ADR 1932 placed the indication, and it is not re-filed here. |
| K.1: a processor may decline schema-driven page generation | the same sentence's `declined` clause; nothing shows a generated page | Holds. The permission is taken and said. |
| K.2: `/XFA` is a stream holding the whole resource, or an array of packets | `Resource::read`, `xfa::merged`, `resource_text`, `stated` | Holds for both forms. The match is copied four times (**X11**), and `MAX_PACKET_BYTES` is checked after the decode (**X02**). |
| K.2: a packet is a name and a stream; the first and last carry `xdp:xdp`'s tags | `resource_text` (rooted or not), `from_packets` (by name) | Holds. |
| K.2: the config packet "shall be used to properly process the form template and associated data" | the static half's `Config` (pictures, extended mapping declined, `preSave`/`preSubmit`) | The static half partly holds it: `prePrint` is unread (**X13**). The merge reads no config at all (**X05**). |
| K.2 writer: field objects present for each XFA field | no writer adds XFA fields | Not reached: nothing here creates fields. |
| K.2 writer: XFA values consistent with `/V` | `Datasets::keep`, at every save (ADRs 2396, 2414, 2434) | Holds for a static form with a `datasets` packet. It fails where the record or global reading is wrong (**X03**), where a value XML cannot hold is written raw (**X07**), and where there is no `datasets` packet (**X10**, loud). A pageArea's default `occur` turns it off for the whole form (**X04**). |
| K.2 writer: SOM names connect field names | `Template::resolve` | Holds. |
| K.2 writer: no `/A` or `/AA` on fields with XFA actions | no writer adds either | Not reached. |
| Table 29 `/NeedsRendering` | `stated`, and the report sentence | Holds. |

## The static half

- **Binding (datasets to field values).** Direct, explicit and global bindings follow chapter 4.
  The record and global data are read differently from the merge and from pages 531 and 176
  (**X03**), and so is a mixed-content value (**X08**).
- **The writer.** Its splice keeps every byte it does not change, and it names what it cannot
  write. It does not refuse a character XML cannot carry (**X07**), and it creates no `datasets`
  packet where there is none (**X10**). Its namespace-less added elements were not taken (see
  below).
- **Pictures.** Bounded only by the picture's length, not by the value. A date
  clause of `*`s enumerates whitespace splits combinatorially, a numeric `8` recurses once per
  fraction digit, and a predefined body from the locale set skips the 512-byte bound (**X16**).
  Three parse departures are small (**X17**), and page 1181's acceptability rules are unchecked
  (**X18**). The percent direction (page 1181's prose against its Example 26.27) and a non-matching
  text input (Example 26.11 against 26.32) are conflicts inside the text. The code names its side
  of each, so neither is re-filed.
- **Validations and events.** These hold as read: the three tests' defaults (pages 880–881), the
  applicability table and order (pages 381–382), the canonical value (page 382), empty content
  (page 396), `docClose` gated on errors, the merge's calculate/validate/initialize order (page
  407, Rule 3), and the cascade's bounds (10 000 activations, 10 million steps, 64 MiB). Three
  departures were found: `prePrint` (**X13**), `scriptTest="warn"` (**X14**), and the validations
  page 405's Rule 1 puts before an exit (**X15**).

## The merge's first slice

- **Its 28 tests** each name a page, and each expected value is derived from the text. One gap:
  no test covers the `occur` case where the two readings disagree (**X12**).
- **`occur`'s defaults.** No erratum or later text was found. The held pdf-issues set
  (`doc/errata/issues.jsonl`) has four XFA issues (558, 597, 756, 797), and none is about `occur`.
  XFA 3.3 is the last edition, and ISO 32000-2 cites 3.3 alone. Page 786 agrees with the majority
  that `max` takes `min`'s value, and parts from it only on `initial`. So the reading stands as
  ADR 3917 chose it, and two things follow from it. Page 338's own example loses its optional
  section under it (**X12**). And page 786 gives `pageArea` and `pageSet` other defaults, which the
  reader does not take (**X04**).
- **`bind`'s modes and `dataRef`.** `once`, `none`, `global` and `dataRef` (`$data.`,
  `$record.`, `$.`, bare, `[n]`, `[*]`) match pages 176 and 199–200, and what the merge does not
  follow is declined. A `choice` set looks at one level where page 349 says width-first (**X06**).
  `mergeMode`, the config's records and further records are merged by default without a word
  (**X05**).
- **Budgets.** `MAX_FORM_NODES` and the explicit stack hold the size and the depth. The work
  per instance is not bounded: it is quadratic in the records (**X01**).

## Security of the XFA readers

- **Entity expansion: none.** `xmlparser` hands back a DTD's tokens, and `xml::parse` ignores
  them. `unescape_noting` expands only the five predefined entities and character references,
  and keeps any other reference as written, so no billion-laughs shape exists.
- **Depth 256, 2²⁰ elements, 16 processing instructions per element** hold, each checked before
  the push.
- **Size**: the 32 MiB bound comes after a decode of up to 1 GiB (**X02**).
- **Time**: the merge's search is quadratic (**X01**), and the picture walk is combinatorial in
  a date clause's `*`s and recursive in a numeric `8` (**X16**).
- **The `xfa_merge` fuzz target** reaches the reader, `Template::read` and the merge through
  `FormDom::from_xdp`, with four seeds shaped like the chapter's examples. It does not reach the
  array form, `config`, `localeSet`, pictures, `validate` or the writer, and it asserts no wall
  time (**X09**).

## Fix groups, in order

1. **G1-merge-budgets** (X01, X05, X06): the cursor index first, because X06's width-first walk
   should share it, and then the merge's declines.
2. **G2-reader-budgets** (X02, X16): a public bounded decode in `pdf-syntax`, and a step budget for the picture walk.
3. **G3-static-half-readings** (X03, X04, X08, X12): one record and one global reading shared
   with the merge, then `occur` by class, then the XML normalisations.
4. **G4-datasets-writer** (X07, X10).
5. **G7-static-half-events** (X13, X14, X15).
6. **G8-pictures** (X17, X18). X16 is in G2.
7. **G5-fuzz** (X09), after G1, G3 and G4, so that the new targets start from the fixed readers.
8. **G6-teaching** (X11).

## Not taken

- **The writer's added elements carry no namespace prefix** (`datasets.rs:387`). This tree reads by
  local name, so they read back. Whether XFA's data loader would call them a different name was
  not settled from the text, and the corpus's data has no prefixed elements.
- **Validation items held as choices or uncertain.** A warning-level script or format failure counts
  toward `validationState` (page 397 gives no level). Validations are not re-run after `initialize`
  at a merge (page 407's Rule 3 fixes only the order). The null test applies even where the
  template states a default (page 381 against page 396's example). An unparseable validate picture
  counts as a failure at a submit. And `preSave` runs no format test (ADR 2434's choice).
- **Picture items that are representation choices or conflicts in the text**: null against empty
  (Example 26.37), a field type breaking an ambiguous category (page 1157 makes it an error, and the
  code's test pins the tiebreak on purpose), `zero{9}` against `0.0` (Example 26.36's row is
  inconsistent with `9`'s one-digit rule), and a compound of two clauses of one category.
- **K.1's 'when they are interacting'** against a report said once: ADR 1932 placed it, so it is
  not re-filed.

## Not read

- `pdf-transform/src/redact/xfa.rs` and `pdf_model::xfa::redaction`, where round 2306 is working.
- The XFA JavaScript and FormCalc engines (`pdf-script`, `pdf-formcalc`), beyond the hooks
  `activate.rs` calls. Review 2307 audited their budgets.
- `submit.rs` and `package.rs` beyond their call sites; `canonical.rs` and `locale.rs` beyond what
  the picture comparison needed; `xfa-barcode`.
