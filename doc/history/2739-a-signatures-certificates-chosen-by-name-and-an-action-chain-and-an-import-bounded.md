# 2739 — A signature's certificates chosen by name, and an action chain and an import bounded

2026-12-10, `pdf-viewer-lane6`, branch `round-2739` (486d27e02). The audit lane: G10b, Q012, R06.

- **2499-G10b** (ADR 6117): the file-order cut was three. `cms.rs` kept the first 64
  certificates, so the policy search's `.take(64)` alone changed nothing; the read bound is the
  store's (1024), the policy search takes every certificate for `validate_constrained` to choose
  by name, and an attribute certificate's issuer is chosen by subject before `MAX_CANDIDATES`.
- **2498-R03, re-verified**: every site its `covers` names (N02 N07 N08 N10 Y01 Y03 Y04 Y05 Y06
  L03 L05 L07 D10 Q10, and L09) is fixed by an earlier ADR. None open; C7's gate is unbuilt.
- **2498-R06, re-verified**: U10, U09, L02, B03, N06 fixed earlier; D07, B13, Y07 open.
  **D07** (ADR 6118): an action walk charges each action's `/State`, `/T` or `/Fields` length to
  one allowance of 2^20 before reading it; past it the action is not performed, the cut recorded.
  **B13** (ADR 6119): `match_to_document` prices the pairs before building one and refuses the
  file's values whole past 64 MiB, said on `Imported::refused`; it returns `Matched`.
No owner audit file edited. No ledger row changed. Two classes added to `repairs::CUTS`.

**Plants.** G10b: three tests failed on the old code (`64` kept of `65`; `NoChain`;
`Undecided(NoIssuerCertificate)`). D07: 255 actions over a shared `/State` of 2^17 entries
aborted the child at 256 MiB counted. B13: 2048 fields `x` sharing an `/Opt`, 64 widgets, the same.

**Teaching.** Re-read whole and stamped: the signature walk's Stages 1, 2 (item 3: the read bound
is not the search's) and 4 (item 5: every carried certificate, chosen by name); the form-field
walk's Stages 1, 3, 4 and whole walk (`view/fields.rs`; the import is outside it, unchanged).

**Gates.** `final.sh`, fuzz (`Matched`) and the Windows lint added. First run, `-p pdf-signature
-p pdf-model`: all 0 but doc 101 (a public constant linked private ones) and conf 100 (new
classes not in `CUTS`, three conversions unmarked, this paragraph). Fixed; rerun with
`-p pdf-archive` on one stamp: fmt 0, clippy 0, bins 0, nextest 0 (4669 passed, 32 skipped;
audit-diff failed 0, expected 0), doc 0, fuzz 0, windows 0, conf 100: `records`' length budget
alone, this record then at 45 lines, now cut to 40.

**Trap.** A cut at one site may be shadowed by an equal cut upstream: G10b's `.take(64)` read a
list `cms.rs` had already cut at 64, so removing it alone would pass no plant.

**Left, in order.** (1) R06's Y07: one `/JBIG2Globals` decoded and piped per image naming it
(`image/jbig2.rs::jbig2_bilevel`); memo it per object id beside the image caches, in bytes.
(2) Whether same-named fields of one FDF file compose entry by entry (ADR 3965 within a file).
(3) R03's C7 gate. (4) From 2731: an inline image's colour space without a sink; U15; Q017.
