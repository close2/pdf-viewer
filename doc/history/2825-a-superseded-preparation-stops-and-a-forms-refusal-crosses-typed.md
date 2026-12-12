# 2825 — A superseded preparation stops, and a form's refusal crosses the wires typed

2026-12-12, `pdf-viewer-lane6`, branch `round-2825` (b027b2a3c). The audit lane: review 2317's C07 to
the owner and C08's rest, review 2315's E14 rest.

- **2317-C07** (ADR 6696): **Q2326 filed**: the bound on what starts (today) against a reservation
  before each decode (exact, caps a page's decodes at two) against a check at abandonment (exact,
  hangs a page on a decode that never ends); recommendation (a). Nothing built.
- **2317-C08's rest** (ADR 6805), **premise held**: `Preparation` carries a `PreparationStop` that
  `run` looks at before each part (outline, page tree, sections); the bound is the part under way,
  which `pdf-model`'s `MAX_ITEMS` and `MAX_NODES_VISITED` already end. `Prepared`'s parts are each
  `Option`, and `Open::prepared` keeps what was read. The confined worker raises the flag where it
  drops an earlier answer and prepares the document then in front once that thread ends. Failing
  first: the three tests did not compile (`stopper`, `read_parts`, `Preparing::stop`); the worker's
  runs in a child process, which counts its own threads.
- **2315-E14's rest** (ADR 6806), **premise held**: `FormError` (and `EventError`, `Class`) carried
  typed on the script worker's `form_wire` and the confined `form_calls`, one codec per wire in its
  own primitives; an unknown tag refused by name; a round trip per variant in each crate, whose list
  names every variant in a match; the script worker's `VERSION` 2 → 3; the host's own bounds cross as
  `Unasked`. Failing first: the codec tests did not compile. No owner audit file edited.
- Teaching: form whole/3/4, page whole/7, signature whole/5, copy whole/2/3/5 re-read whole (none
  made untrue); stamped. Form stage 4's "the confined window is pinned `off`" (lines 411–412) was
  already stale against ADRs 5382/5397/5501; not this round's, reported.

Ledger: no row moved (no clause touched). `expected-failures-current.json` unchanged (no entry for
these crates).

**Gates.** `final.sh` (`-p pdf-script-worker print-windows viewer-accessibility viewer-confined
viewer-core viewer-device viewer-ffi viewer-gtk viewer-host viewer-qt viewer-ui`, with `audit-diff` and
`fuzz`), one run on the final source: fmt 0, clippy 0, bins 0, windows 0, nextest 0 (2436 of 2436),
audit-diff 0 (failed 0, expected 0), doc 0, fuzz 0; conf 100 on two documents only — a `§` after T.88
in Q2326 and this paragraph's placeholder — both fixed, then `cargo nextest run -p conformance`: 0 (540 of 540).
Before it: `clippy -p pdf-script-worker --features engine` 0.

**Left, in order.** (1) Q2326's answer, then C07 as it says. (2) Q2312's answer, then `quorra-print`'s
list. (3) The windowed hosts' reopen raising `PreparationStop` (ADR 6805's consequence). (4) Form
stage 4's stale sentence. (5) Q2302's answer, then ADR 6614's switches.
