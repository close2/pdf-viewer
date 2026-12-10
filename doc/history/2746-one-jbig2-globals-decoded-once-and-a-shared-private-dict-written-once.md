# 2746 — One JBIG2 globals stream decoded once, and a shared Private DICT written once

2026-12-10, `pdf-viewer-lane6`, branch `round-2746` (c1db1f1d5). The audit lane: R06's Y07, L08's
inline image, U15's output half, Q017, and ADR 6119's FDF question.

- **2493-Y07 / 2498-R06** (ADR 6173): each `/JBIG2Globals` object's filter output is held per
  document (`GlobalsHeld`, 64 MiB, least recently used dropped) and shared by every image naming
  it. Left: the per-image pipe copy and the worker's segment decode (`hayro-jbig2` 0.3 keeps no
  dictionary between requests). R06 now has no open site.
- **2495-L08, the inline image** (ADR 6174): re-verified, the refusal *was* carried, under
  `<inline>'s /ColorSpace`; it is now under the resource name `/CS` gave (`Scan::colour_space_resource`).
- **2492-U15, output half** (ADR 6175): kept Font DICTs are grouped by Subr INDEX and Private DICT,
  each written once, `Subrs` naming the INDEX by distance.
- **Q017, re-verified**: W07 to W10 are fixed with their tests in `pdf-archive-convert` and
  `pdf-archive`; none open.
- **FDF same-named fields** (ADR 6176): the clause's reading, not a choice — §12.7.8.3.2's
  sentence is per dictionary, so a second of one name replaces only what it states. No Q asked.
No owner audit file edited. No ledger row changed (7.4.7, 8.9.7, 12.7.8.3.2 stay `implemented`).

**Plants.** Y07: an 8 MiB run-length globals named twice ran its filter twice (misses 2, not 1).
Inline: nothing reported under `/Cs1`. U15: two Font DICTs naming one Private DICT read back from
the subset as two. FDF: `/V (imported)` then `/SetFf 1` in one file drew the file's value.

**Teaching.** Re-read whole and stamped: the page walk's Stage 3 (its refusal sentence now names
the inline image, ADR 6174); the form walk's Stages 1, 3, 4 and whole walk; the text walk's
Stages 1 and 2. Only the first needed a correction.

**Gates.** `final.sh`, `-p pdf-model -p pdf-font`, fuzz (`Scan`) and the Windows lint added: fmt 0,
clippy 0, bins 0, nextest 0 (4030 passed, 24 skipped; audit-diff failed 0, expected 0), doc 0,
fuzz 0, windows 0, conf 100: `repair_census` wanted a `// not a repair:` at two lock-poison
reads in `jbig2.rs`. Marked; conformance rerun on the final source with this record.

**Trap.** A leftover written by the round that left it can be half stale: ADR 6009 said an inline
image's space had no sink, and the plant showed it had one and named the wrong thing.

**Left, in order.** (1) Y07's worker half: a globals dictionary kept in the worker, which needs
`hayro-jbig2` to decode globals apart from a page. (2) R03's C7 gate. (3) The queue's next
hostile-input group after Q017.
