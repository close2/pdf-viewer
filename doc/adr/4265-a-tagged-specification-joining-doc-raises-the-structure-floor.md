# 4265 — A tagged specification joining `doc/` raises the structure floor, and is named

Session 2457. Status: **accepted**. Context: ADR 1075 (the bound sits beside the population it
admits), ADR 3634 (the population read with `ITU-T-H.264-202606.pdf`), trap 43.

**What turned.** `viewer-core`'s `accessibility_census` on main counts 116 documents with a
§14.7.2 `/StructTreeRoot` against a whole-population floor of 115, and the ratchet refuses one of
slack. No commit turned it: `IOGP-373-07-02-2026-07-v74.pdf` was put in `doc/` on 2026-11-28, after
the floor was last moved (6116e221a, 2026-11-25), and its catalog carries a `/StructTreeRoot`
(`pdfinfo` calls it untagged because it states no `/MarkInfo`, which is a different question). The
post-merge train's worktree lacks it and `ITU-T-H.264-202606.pdf` both, so there the tier is
skipped by name and the train printed 114.

**Decision.** A ratchet moving the right way: the floor is 116, and the document joins
`RATCHETED_SPECIFICATIONS`, because a floor that counts it must skip, out loud, on a disk without it
rather than fail there. Twelve other whole-population floors move with it to the populations one
run printed: 211 of the document's 213 pages answer (3513 → 3724), its other two reach none of
their content (63 → 65), and its elements, cells, header associations, annotations, lines and
characters raise theirs. That run's tree also carries ADR 4263, whose own rise is the tracked
"field characters with extents" floor (1592 → 1614).
