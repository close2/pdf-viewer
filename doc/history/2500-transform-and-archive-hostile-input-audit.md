# 2500 — The transform suite and the archive converter audited for what a hostile input can make them do

2026-12-03, worked in the worktree `pdf-viewer-audit`, on main at `54a5b3801`. This is a read-only
audit of `pdf-transform` (the verbs, the broker and the PDF/A converter) and of `pdf-archive` (the
validator), read against CLAUDE.md principle 3, A834 and review 2498's shapes.

Review: `doc/reviews/2500-transform-and-archive-hostile-input-audit.md`. Findings:
`doc/reviews/2500-transform-and-archive-hostile-input-audit/findings.json` (`2500-W01` to `W18`:
10 high, 5 medium, 3 low). The high ones:

- a window's PDF/A conversion runs the whole converter and validator unconfined in the window's
  process, with no stop and no word, while the command line's worker for the same plan exists;
- every inherited page attribute is read by deep-copying each ancestor per page: O(P^2) on a flat
  tree, in five verbs, the converter and the validator;
- two parent-tree writers resize an array to the file's /MCID, and the lattice-mesh reader
  allocates /VerticesPerRow before reading a vertex: each aborts from a few bytes;
- five walks are bounded by depth alone (the redaction's forms and `privatise`, the converter's
  action chains and embedded-file tree, the validator's Separation and /Order walks), and the
  redaction's `reaches` fails open at its bound;
- the validator checks one embedded PDF once per file specification naming it.

What holds: the command line's confined route and its note, merge's closure walk, the redaction's
copy, polygon and sample bounds, the photograph's shared pixel budget, the survey's token budget.

Three Sonnet censuses were run (converter walks, verb walks and decodes, validator walks and
decodes); their leads were re-read before filing. Findings of 2307, 2385, 2472, 2474, 2490 and
2496 to 2498 were not re-filed.

Question Q1751 was filed. No ledger row moved.

**Gates.** None ran. The brief makes this round read-only with no `cargo` command of any kind, and
it changed no code. No gate ran (0 of 0).
