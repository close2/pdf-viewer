# 2711 — The ledger's Rust names read whole, and the counts in its notes made commands

2026-12-10, `pdf-viewer-lane7` on branch `round-2711` (606dfe617, `main`).
**The programs** (ADR 5893). `--bin names` now reads every ledger note, each path whole: every
segment declared under the one before it, a module holding what its directory's files declare.
Round 2707's check passed `Unsupported::BlackGeneration` on its last segment; the new gate
(`tests/names.rs`) plants that path against the real index, and a note planted with it failed the
gate, reverted. First run: 66 findings; reading an item as under the module its file sits in and
the prelude's types as `std`'s left 29 (26 notes), each corrected against the code — renamed
functions, the wrong module (`image::adobe_transform` is `pdf_sandbox::jpeg`'s), five foreign
items given their crate, and two false claims: §12.3.2 and §12.3.5 said an outline click sends
`PageTarget::Destination`, which ADR 0144 never built (it sends `Command::Activate`), and §12.8.4.5
named a counting method `SecurityStore` no longer has. After: 0 of 3194.
`quote::quoted_spans` skips a mark inside a backticked code span (test first, failing on §9.4.3's
`` `"` ``); §9.4.3's note now backticks its operators. `verbatim`: before 3165 quotations, 3030
verbatim, 0 case, 0 diverging, 135 absent; after 3165, 3038, 0, 0, 127. The five held quotations
(§7.5.5's Table 17 sentence, §9.6.4's `/CharProcs`, §9.10.2's step a), §10.7.4's pixel-centre
rule, §14.7.1's separation) now quote the sentence each claim rests on; the rest are attributed.

**The notes** (ADR 5861). Corpus counts and other renderers' figures out of §7.4.6, §7.4.4.1,
§8.4.3.2, §9.5, §11.6.4.3, §11.6.5.1 and §11.6.6, each replaced by the census or ADR that holds it.
**The order**, on 606dfe617^'s tree since the ranks moved with 2707's commit: from §9.6.5.4's
successor §9.7.6.2 through §8.6.7, §8.6.8, §8.7.4.3, §8.10.2 (`attachment::associated`'s callers now
pass a page and an annotation, not the catalog), §8.10.4.1, §8.11.2.2, §8.11.2.3, §8.11.3.3,
§8.11.4.5, §7.4.1 and §7.4.3: claims read true, counts and figures out. A count sweep over the
next twenty-one (§7.5.8.2 to §11.7.5.2) took the same out of §7.6.6, §8.6.5.5, §9.8.3.3, §7.8.2,
§7.8.3, §11.6.3, §9.6.4, §7.3.3, §7.3.8.2 and §7.6.4.2; their claims are not yet read.

**Gates.** `final.sh` over `conformance` alone (the only crate touched; not windows-checked).
First run: fmt 0, clippy 0, bins 0, nextest 100 (527 run, 1 failed: this record's Gates paragraph;
`audit-diff.py`: failed 1, expected 0), doc 101 (a public doc linking the private `code_spans`;
fixed), conf 100 (the same test). The final run's statuses are the report's.

**Left, in order.** (1) Read the claims of the rows from §7.5.8.2 on (`reading_order -- 7 8 9 11`
on this tree, the rows this commit did not touch first). (2) Performance figures still written
into notes (callgrind counts in §11.6.4.3, §7.8.2, §7.3.3) are derived facts too; ADR 5861 names
only counts and other renderers', so whether they go is a question first.
