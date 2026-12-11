# 6253 — The refusals ranked again, and five outright classes taken to their clauses

Session 2756. Status: **accepted**. Nothing is built. Q2257 is answered: ADR 6533.
Context: ADR 5974, the first ranking, whose method this repeats; ADRs 1269, 1952, 2358, 2680,
2692, 2748, 4718 and 5855; `doc/questions/A48`, `doc/questions/A779`. Clauses: ISO 19005-2 and
ISO 19005-4 sections 6.1.2, 6.1.3, 6.3.3, 6.9/6.10 and 6.2.11.7.2; ISO 32000-2 §7.5.2, §8.11.4.3,
§9.7.4.2, §9.10.2, §12.5.5 and §14.3.3 with Table 349.

## The ranking

The method is ADR 5974's. `tools/archive-cross-check.py`'s conversion stage runs with `--report=json`
added to each run, over `doc/corpora` and `doc/veraPDF-corpus` at six targets (3 411 sources, 20 466
conversions). Each report's `decided` rows are counted by `decision = refused`. A row *stops* a
source where it is the only row that source is refused over. Rows decided `unauthorised` are counted
the same way, in conversions that refuse nothing outright. The scripts are round 2721's `rank.py`
and round 2728's `auth.py`. The counts belong to the run and are not restated here.

The outright classes ranked in the same order as in ADR 5974. Nothing has moved them since, because
rounds 2721 to 2749 answered authorise-only classes. The five that brief 2756 names were read again,
source by source.

## The five classes

- **`file-structure/file-header`, PDF 2.0 at part 2.** Every source it stops is one of three kinds.
  - veraPDF part 4 and PDF/UA-2 fixtures. Their PDF 2.0 constructs are `/AF` and `/AFRelationship`,
    a file specification's `/Thumb`, a page's `/OutputIntents` and structure namespaces outside
    ADR 4815's reach.
  - `pdf-differences` sources whose header states `%PDF-3.n`. ADR 2692 refuses these at part 2.
  - Two `pdf20examples` files. One holds a page-level output intent naming a profile other than
    the document's. The other states `/UseBlackPtComp /ON`. Removing either changes how the
    producer asked the page to be drawn, and a PDF 1.7 reader reads neither. So neither is a
    restatement, and ADR 4718's construct-by-construct rule refuses both.

  PDF/A-4 admits every one of these sources.
- **The 4/4e information dictionary**
  (`document-information-dictionary-holds-only-a-modification-date`).
  - 27 sources state a key Table 349 does not define, and a run with no profile answers `unmapped`
    with `stop`. `carry` (ADR 2680) loses nothing and states only where the value came from. Under
    `state-every-loss` all 27 are written, and all 27 pass veraPDF 1.30.3 at `--flavour 4`. But
    the namespace `carry` writes into is this project's, not the standard's. The decision table
    admits a rewrite without a profile only where it is `Mechanical` or `Stated` by the standard,
    and `carry` is neither. Whether the default may carry is therefore the owner's call: **Q2257**.
  - The two remaining sources keep a PieceInfo ModDate the packet contradicts. That is ADR 2748's
    `disagreeing` answer, and it stays.
- **`optional-content/configuration-names`.** The real sources are Acrobat's
  `/D << /Order [] /RBGroups [] >>` over one group, with no `/Name`.
  - §8.11.4.3 makes the name a label for a user interface, so the file holds no name to find.
  - A48's line forbids filling in an absence on the converter's own authority.
  - The operator's `name-template` (ADR 1952) is the route.
- **`annotations/appearance-dictionary-present`, and its part 4 twin.** Fixtures only.
  - Most are a subtype whose clause states no artwork, which is the fence.
  - The rest are a check box or radio button widget with no appearance dictionary.
    §12.7.5.2.3 names each appearance state by a value of the field, and the file states neither
    the states nor how each looks.
- **`fonts/to-unicode-values-are-usable`.** Twelve sources are fixtures whose code selects a glyph
  name in neither the Adobe Glyph List nor Annex D (ADR 5974). The one real source is JHOVE's
  `emi15514-sup-0002-SupinfoS2`. Its composite fonts have the `Identity` ordering and a map with an
  unusable value. §9.7.4.2's CID states no character, and §9.10.2 gives no other route.

## Consequences

- No source moves this round. Q2257's first option would move 27 sources at 4 and 4e.
- The next outright classes below these each stop twelve sources or fewer, and each carries its
  sentence from ADR 5974.
