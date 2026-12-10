# 2730 — The signature walk re-read and stamped, and the script worker's loss taught

2026-12-10, `pdf-viewer-lane7`, branch `round-2730` (`8432abe7e`, `main` after round 2727).

- **G8-signature.** `how-a-signature-is-verified.md` was re-read stage by stage against today's code
  and stamped. `UNSTAMPED` now holds only G4-pdfa. W52 and W53 were already taught. **The whole walk**:
  the window does not send `Command::Report` through `report.rs::owed`. `Due::after_a_frame` says the
  report is due, and the `quorra` window sends it from `surface.rs` (W55). **1**: `EdDSA` over the
  document's own bytes is the one route that holds every signed range (`signed_bytes`, W54).
  **2**: the first `SignerInfo` is read and the rest are counted. **3**: trusted lists are a second
  source of anchors, and `verdicts` returns early only without both (W08). The search is
  `validate_constrained`, not `validate_for`. `status` asks one certificate, and `worst` composes
  the path's answer (W56). The signature's own timestamp goes through
  `signature_timestamp_established`. `ScopedByDistributionPoint`'s condition is now stated right,
  and "a matter of policy" is RFC 5280 §6.1's. **4**: a fetched copy is bound by
  `fetched_binding` and enforced by `enforce_fetched` (W07, ADR 2624). The trigger that said it was
  not is gone. Policy binding is each syntax's reader's, and trust conditions go through
  `validate_constrained`. **5**: `listed_or_local` calls `Verdict::reached` itself for a listed
  service. `under_suites` (ADR 4011) also withholds the word, and a verification not over the
  document's bytes leaves `UnderTheSignersKey` undecided. The current file is read only where the
  signed revision states nothing. `forget_about` also runs on a fetched copy or revocation material.
- **W50.** The form walk's stage 4 teaches a lost script worker: `Cause`'s three ways, `lose` and
  `Death::sentence`, a replacement only at the next trigger, `restore` from `State::fields` and
  `State::library`, and `MAX_DEATHS` (ADR 1609, RFC 0008 §6.8). Stage 4 was re-read whole and
  restamped. Its files had not changed, so its hashes are the same.
- **Notes.** Every note names its files by full path, and each note gained the files its sentences
  rest on. Lane 6's round 2725 edits `signature.rs`, `trust.rs` and `security_store.rs`. This walk
  owns them (ADR 6021, decision 3), so whichever round merges second owes their stages' re-read.
  **G4-pdfa stays unstamped**: lane 4 changes the converter every round. No ADR was needed, and no
  ledger row moved. Every *Run it* was run and holds: the corpus line, 1/1 and 1/1. The window's
  four `note:` lines are byte-identical to the example.

**Gates.** One `final.sh` over `conformance` (stamps equal): fmt 0, clippy 0, bins 0, doc 0;
nextest and conf 530/531, both failing only on this record's Gates paragraph, then unwritten, which
`records` passes since (1/1). The audit difference named that test alone, against 0 expected.
`teaching` exits 0 (7/7).
