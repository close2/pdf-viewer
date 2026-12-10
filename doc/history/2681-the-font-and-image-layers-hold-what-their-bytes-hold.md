# 2681 — The font and image layers hold what their bytes hold

2026-12-10, `pdf-viewer-lane6` on branch `round-2681` (4520e8fa9, `main`). The audit lane: round
2675's owed clip witness, then the queue's Q009 (reviews 2492 and 2493, read with 2498).

- **2491-Q02's clip, witnessed.** `hostile_budgets::a_text_clip_that_never_reaches_et_is_asked_of_the_list_bound`:
  a mode-7 text object that never reaches `ET`, so its clip is never charged as a clip. It fails with
  the clip and composited counts planted to zero in `run.rs` and `show.rs`, and passes restored.
- **2492-U03** (ADR 5653). A bare CFF's glyph names are one `Arc<str>` per string identifier, shared
  by every glyph and code; a name past 1024 bytes refuses the program by name. The figure is a
  choice: Technical Note #5176 is not in `doc/specs/`, and ISO 32000-2 Annex C keeps 127 as history.
- **2492-U04** (ADR 5654). Each Private DICT and Local Subr INDEX is read once by where it is, in
  `Parts::read`, the copying writers (`privates_shared`), `misstated_entry` and the cids-given
  read-back; the subsetter keeps every subroutine only of the Font DICTs a kept glyph uses.
- **2493-Y01** (ADR 5655). `apply_soft_mask` asks `combined_grid` of the decoded grids; a pair past
  it goes to the device apart, as a stencil's does.
- **2493-Y02** (ADR 5656), in part. A tuple of at most 16 bits is converted once through an exact
  table, and 16-bit images of one or two components are memoised. Wider tuples are argued under
  ADR 1809 and review 2498's C9 reading; their host half is owed with R12 and A1743.
- **Ledger**: no row edited. §9.6.5.2, §9.9, §11.6.5.2, §8.9.5, §8.6.6.4, §7.4.8 and §9.3.6 stay
  `implemented`; these changes add bounds, not readings.

**Fail first.** Every new test failed on its plant: U03's two (an abort at the 16 MiB ceiling, and
`Ok` past the name bound), U04's three (aborts at 64 MiB), Y01 (a 4 GiB allocation refused), Y02
(killed past 20 s of processor time; 3.4 s now), and the Q02 clip witness.

**Gates.** `final.sh` over `-p pdf-font -p pdf-model`: fmt 0, clippy `-D warnings` 0, pdf-sandbox
bins 0, nextest 0 (3961 passed, 24 skipped; `audit-diff.py`: failed 0, expected 0), rustdoc 0,
conformance 0, fuzz check 0 (`NameKeyed`'s fields and `CffError` changed), the Windows lint 0, the
release sandbox worker 0 and the corpus gate 0, on the second run. The first run's conformance stage
failed on this record (no exit statuses, two paths outside the tree) and on a test comment citing a
"Table A1" ISO 32000-2 does not caption.

**Trap.** A shared structure has two keys. Memoising U04 by the Private DICT alone left a second
product: 65 535 Private DICTs may each locate one Subr INDEX, which `misstated_entry` read 65 535
times (41 s). Key the INDEX by its own offset.

**Left, in order.** (1) Q010: 2495-L01 to L04. (2) Y02's host half, with review 2498's R12 sites
(A1743). (3) `MaskedAtDeviceScale::samples` combines on the finer of the base's and the device's
grids, each bounded alone. (4) `GlyphNames` still copies a built-in name per code (256 at most).
