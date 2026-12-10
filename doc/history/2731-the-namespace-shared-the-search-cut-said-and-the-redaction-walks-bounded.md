# 2731 — The namespace shared, the search's cut said, and the redaction's walks bounded

2026-12-10, `pdf-viewer-lane6`, branch `round-2731` (3d89c3441). The audit lane: Q015, G10, Q016.

- **2499-G06** (ADR 6053): an element's namespace is its declaration's `Arc<str>`, and no
  expanded name is stored; `ExtensionName::Element` and `Assertion::Unrecognised` carry the
  namespace and the local name. No byte allowance: nothing is copied per element any more.
- **2499-G10** (ADR 6054): the candidates are chosen by issuer-name chain (and indirect CRL
  issuers) before `MAX_CANDIDATES`; a search a bound cut is `Trust::Cut` with its `SearchBound`,
  `Reservation::PathSearchCut` in the verdict and `Found::Cut` in the policy search.
- **2500-W04** (ADR 6055): a lattice's `/VerticesPerRow` past its data's bytes is refused by name.
- **2500-W05** (ADR 6056): the redaction's walk charges each stream it enters its length and
  4 KiB against 256 MiB, and refuses the page as `redact/walked-content`.
- **2500-W06** (ADR 6057): `privatise` decides reachability once, forward then back with no
  depth, and copies each reaching object once into a reserved slot.
No owner audit file edited. No ledger row changed.

**Plants.** G06: both `hostile_xml` tests aborted at their counted ceilings (2 MiB, 64 MiB);
now 0.93 MiB and 38 MiB. G10: the three trust tests failed on the old selection and report
(`NoPathToAnyAnchor { examined: 0 }`; `Refused` where the bound had cut). W04: panicked
"capacity overflow". W05: 2^17 placements walked whole in 2.39 s, unrefused. W06: sixteen
levels of doubled arrays aborted past 256 MiB counted; a chain of twenty shared forms left the
innermost original in page 1's closure.

**Gates.** `final.sh` over `-p pdf-signature -p pdf-transform -p viewer-core`, with fuzz and the
Windows lint added (`ExtensionName`, `Assertion` and `Trust` changed shape), one run on one stamp:
fmt 0, clippy 0, bins 0, nextest 0 (2011 passed, 14 skipped; audit-diff failed 0, expected 0),
rustdoc 0, fuzz 0, Windows lint 0, conformance 100: this paragraph (filled; `records` passes
on rerun) and two teaching stamps, left unstamped because `stamps.tsv` and the signature walk
are round 2730's files. The text walk's Stage 1 (on `redact.rs`) was re-read and holds as written.

**Trap.** Shape a plant so the old code reaches the cost: thirty levels hit the old search's
depth bound (it shared the original, cheaply) and passed; sixteen showed the explosion.

**Left, in order.** (0) For the merge: stamp the text walk's Stage 1; correct the signature
walk's Stage 3 (`Trust::Cut` among the answers, candidates chosen by name first) and stamp it.
(1) The interpreter the redaction's walk is held to enters every form
placement too: forty doubled forms held 2.9 GB and 372 s before the walk (pdf-model, ADR 1809;
a question for that lane). (2) Q017. (3) An inline image's colour space without a sink. (4)
U15's shared Local Subrs.
