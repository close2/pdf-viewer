# 2725 — The signature walks charged for every step, and the colour refusals carried from every parse

2026-12-10, `pdf-viewer-lane6` on branch `round-2725` (45979a108, `main`). The audit lane:
queue group Q014 (review 2499's G01 to G04), then round 2719's two leftovers.

- **2499-G01** (ADR 6005): the path search counts every placement under `MAX_STEPS`, apart from
  the walks' `examined`, and does not place a candidate whose names reach no anchor within the
  path's remaining length (`reach`, names only, so it never prunes a path the walk would accept).
- **2499-G02** (ADR 6006): `security_store` decodes each stream object once and shares the `Arc`
  across every VRI that names it; the whole store's references stop at 64 Ki.
- **2499-G03** (ADR 6007): each store stream is read under `der::MAX_VALUE` and the store under
  256 MiB, each refused by name (`PastTheValueBound`, `PastTheStoreBound`).
- **2499-G04** (ADR 6008): `StoredCertificates` parses the store's certificates once per document
  and removes duplicates through a set; `with_stored` is linear. `viewer-core` builds it once.
- **L08's leftover** (ADR 6009): a shading's space is parsed with the refusal sink
  (`Conversion::parse_space_reporting`, `Shaded::refused`, `ShadingError::ColourSpace`), and an
  image's refusals are one of its memoised reports; both noted as `Unsupported::ColourSpace`.
- **L05's bound** (ADR 6010): `colour/function-program-instructions` and, beside it, the decode
  bound `colour/function-program-bytes` are cut classes, in `pdf-archive`'s `CUTS`.
`hostile_functions`' L03 test (round 2685's, not an owner audit file) asserted the old wording
and asserts the bound by name now. No owner audit file edited. No ledger row changed (§12.8.4.3,
§8.9.5.1, §8.7.4.3, §7.10.5 stay `implemented`).

**Plants.** G01: the old search did not return within 20 s. G02 and G03: both store tests failed
on the old `security_store` (a fresh decode per VRI entry; 64 MiB held). G04: four calls of the
old `with_stored` over 1 024 certificates of 64 KiB took 56.6 s; the new test runs in 0.3 s. The
four colour tests failed with the sink dropped from both parses and the old `push`.

**Gates.** `final.sh` over `-p pdf-signature -p pdf-colour -p pdf-model -p pdf-archive -p
viewer-core`, with fuzz, the Windows lint and the corpus gate added. The first run was killed at
the link by the shared memory cap; the second, on the same stamp: fmt 0, clippy 0, bins 0,
nextest 0 (5689 passed, 36 skipped; audit-diff failed 0, expected 0), rustdoc 0, fuzz 0,
Windows lint 0, release worker 0, corpus 0, conformance 100 (this paragraph only; filled, and
the rerun of `records` passes).

**Trap.** A count that a report reads cannot double as a budget: charging placements to `steps`
broke seven tests deriving `examined` from section 6.1's order. Count the work apart.

**Left, in order.** (1) 2499-G10 with the step bound's cut. (2) Q015 (2499-G06). (3) An inline
image's colour space without a sink. (4) U15's shared Local Subrs.
