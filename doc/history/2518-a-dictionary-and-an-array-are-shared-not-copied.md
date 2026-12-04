# 2518 — A dictionary and an array are shared, not copied

2026-12-03, worktree `pdf-viewer-lane4`, on main at `d5cb54fe7`. Review 2498's fix group F2,
construction C1, and what A1744 owes through it.

- **`Dictionary`** (ADR 4413) holds `Arc<BTreeMap<Name, Object>>`; `insert` and `remove` copy on
  write. Measured first, by callgrind of `callgrind_interpret` in release on page one of the six
  launch documents against main: −0.6% to −3.8% on every one (the table is in the ADR).
- **`Object::Array`** (ADR 4414) holds `Arc<[Object]>`. The construction sites across the
  workspace took `into()` and the editing readers `to_vec()`, by a diagnostic-driven fixer and a
  Sonnet helper for `pdf-transform`; no reader changed what it computes. Against main, the two
  together: −4.2%, −3.5%, +0.5%, −1.0%, −1.1%, −4.2%; the one rise is rayon's scheduling (ADR 4414).
- **R04's sites** (ADR 4415): N09's recipient lists hold the strings' bytes rather than copies;
  B07, B08, D04's and D11's copy halves and D08 needed no site change. Each has a test from its
  finding, and each failed on main's source (a copy of main with the new tests, 64 MiB ceilings:
  allocation refused, or killed past the processor bound) and passes here. Peaks after, bytes:
  dictionary 7.9 M, array 4.7 M, recipients 3.7 M, B07 6.9 M, B08 66.0 M, D04 50.3 M, D08 10.8 M,
  D11 18.0 M; the `pdf-model` ceilings are 256 MiB for that headroom. Q12 and D07's copy halves
  closed by construction and no peak can show it; their other halves stay with R07 and R01.
- **Empty containers** (ADR 4416): an empty dictionary holds no map, a parsed `[]` shares one
  slice. `Well-Tagged`'s `open_anon_mib` read 0.941 MiB (main 0.812) while its live heap fell;
  glibc's per-thread arena keeps the difference resident. The owner's A1865 accepted it: that band
  is retaken once (0.8 .. 1.1), and the eleven instruction figures and the `peak_anon_mib` of
  `Well-Tagged` and ISO 32000-2 that fell below theirs are retaken downward, the runs beside each.

**Not built, in order for the next F2 round**: the stream view of the file (N12), then B01's
qualified names from parent links without a node allowance (A1744).

**Comments.** Six that said `get` deep-copies now say what is. **Trap.** A fixer that applies edits by byte span must apply innermost spans first and only one
kind of edit per file per pass; otherwise an outer span's end lands inside text an inner edit
already moved. And a Python `s.replace(s[a:b], new)` with an empty slice inserts `new` between
every character: one file had to be restored from `HEAD` and its edits redone. No ledger row moved: §7.3.6, §7.3.7, §7.3.10 and §7.6.5 were already `implemented`. No question.

**Gates.** On `98c538fe7` with this change: fmt, clippy `-D warnings --all-targets` and the
workspace check exit 0; nextest `--lib --bins --tests -j 8` of pdf-syntax's reverse dependents
under `xvfb-run -a`: 9952 passed, none failed, the empty manifest's count; `conformance` exit 0.
After the retake: `state.sh launch` exit 0, 37 figures banded, 0 outside; the raw turn walk exit 0,
36 judged, 0 outside. Earlier: `fuzz`'s check and rustdoc exit 0.
