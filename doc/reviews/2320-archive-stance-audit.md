# 2320 — The archive converter audited against the owner's PDF/A stance

Round 2320, read-only, on main at `30e5cb712`. It audits `pdf-transform`'s `archive/` against the owner's
stance: a company must archive every PDF it can see; the elegant remedy comes first, and otherwise a
stated loss on an appended page; no refusal is absolute, because a profile may accept any loss and the
page states what was removed (A681, A694, A706, and the context of ADR 3680). The findings use 2038's
schema, with a severity, a failing test and a fix group, and are in
[`2320-archive-stance-audit/findings.json`](2320-archive-stance-audit/findings.json). There are 13
findings: 2 high, 6 medium and 5 low. Nothing was fixed, and no `cargo` command ran.

## What holds

- **The appended page composes nothing of its own (item 3).** `statement.rs` and `statement/fonts.rs`
  write only two kinds of text. One is constants: the title, the field labels, each requirement's `asks`
  and identifier, the loss word and its line, and the step words with their static sentences
  (`config::steps::Statement` holds a step word and `&'static str` reasons). The other is facts
  computed from the file: object numbers, `/UF` names, lengths, SHA-256, page numbers, `/BaseFont`, an
  information entry's value as `pdf_syntax::write` serialises it, and the page counts. Characters
  outside printable ASCII are written as `<U+XXXX>`. The page has three bounds, each checked before the
  work it bounds. No configuration key can put text on the page. The amendment's words hold.
- **Losses are typed, and none found is silent to the operator.** Each of the 43 `Loss` words reaches
  the report and `xmpMM:History`. Action removal keeps a removed action's `/Next` chain (ADR 0947's
  second rule). The photograph is stated per page with its text, tagging and optional content.
- **Refusals are sorted by kind.** The 33 `REFUSED_BY_NAME` rows are 12 `TheFence`, 12 `NotBuiltYet`
  and 9 `NotThisTarget`. A775's absolute refusal (`page-tree-holds-a-page-it-counts`) is the only one
  an owner answer makes absolute, and the row says so. `as-if-printed` photographs pages for the nine
  rows in `fenced::ROWS` and for the font row, and `recovered-structure` rebuilds a tree that the
  reader recovered.

## Findings, by the brief's five items

1. **Every refusal.** The rows no profile can lift, with no owner answer behind them:
   - L01 (high): an inline image's LZW or Crypt filter, and an `ri` operand, are `TheFence`. Both
     are content-stream faults outside `fenced::ROWS`.
   - L02: the two CMap rows, although `decide` already answers TrueType routes and page groups that a
     photograph takes away.
   - L03: the implementation limits are `NotThisTarget` even inside a photographed content stream, and
     no profile can name the lower target.
   - L04: an incomplete `xmpMM:History` entry, where removal or carrying the packet by page is possible.
   - L05: `page-tree-node-kids-is-an-array` is called final while `recovered-structure` lifts it.
   - L13: no profile can state the fallback target that answers the 2a fences.
2. **Every loss stated.** L06 (high): `append-statement` is legal at only about thirteen sites, so 23
   of the 43 loss words can never reach the page. These include removed actions, encryption,
   signatures, forbidden and hidden annotations, XFA, transfer functions and metadata properties.
   `state-every-loss` promises otherwise in its sentence. L07: that profile refuses a widget action
   that the profiles which state nothing convert. L08: ADR 3913's cut of producer bytes is Stated,
   and never on the page.
3. **The appended page.** It holds (above).
4. **Claims against checks.** L11: the second verdict cannot see a font program, an ICC profile or
   an XMP serialisation the converter itself writes, because the validator's rows for them are
   `Unchecked`. L12: the overprint-mode gap that doc/todo/72 records is in no review. L10: two
   catalogue mitigations recorded as built have no test naming their sites, and one entry's status
   contradicts the catalogue's own line 63.
5. **The census instruments.** L09: `--remedy-sites` and `archive_unbuilt` share a static predicate.
   It cannot see the photograph, the rebuilt structure or the restated font names, so it prints
   'not built yet' at sites that shipped profiles answer. It also prints those words for every fence.
   `archive_unbuilt` counts documents that the validator fails, not documents that the converter
   refuses.

## Fix groups, in order

1. **G1-photograph-reaches-every-content-stream-fence** (L01, L02, L03, L13): widen
   `fenced::ROWS` and the photographed-away branches, and add a profile fallback target. Q1176 asks
   whether the photograph may widen.
2. **G3-every-loss-on-the-page** (L06, L07, L08): one statement entry per reported removal, and
   `append-statement` legal at every discard site. Q1177 asks whether Stated removals count.
3. **G4-census-says-what-the-converter-does** (L05, L09): retype the page-tree row, and count refusals
   from `apply`.
4. **G2-metadata-lossy-routes** (L04).
5. **G6-check-what-the-converter-writes** (L11, L12).
6. **G5-catalogue-and-tests** (L10).

## How it was read

The round read the stance (A681, A694, A775, ADR 1942, ADR 3680, ADR 3913, ADR 3914, ADR 2498, the
scope ratification of the photographed page) and `archive/`'s decision table, `decide`, `config.rs`'s
statement rules, `config/steps.rs`, `statement.rs`, `fenced.rs`, `page_tree.rs`, the rebuild path in
`mod.rs`, `actions.rs`'s header, the shipped profiles and both instruments. Two Sonnet subagents did
two text censuses: every `REFUSED_BY_NAME` row and every `Because`/`Refusal` construction (971
outside the tables, mostly `NotBuiltYet` returns inside remedy helpers whose callers gate them), and
the 91 entries of `doc/pdf-a-mitigations.md` against code and tests. `--remedy-sites` was run under
five profiles, using a release binary built from another lane's tree before `bf7647a85`. That
commit's two rows (XMP character data and iccMAX) show stale in that listing, and no finding rests
on them.

**Not read**: `as_drawn.rs`, `preserve.rs`, `rewrite.rs`, `report.rs`, `fonts/` beyond its row table
and `photographed.rs`'s header, `prepare/` outside `appended_pages.rs`, and the 870 helper-level
`NotBuiltYet` returns one by one. None of reviews 2307 to 2316 covers this ground. 2315-E07 and E15
touch `archive/`'s error mapping, and they are not re-filed here.
