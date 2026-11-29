# 4003 — ETSI TS 119 172-4 V1.2.1 governs the EU level, and its rule set is the host's

Session 2359, a clause round. Status: implemented. Rows: §12.8.3.4.5. Context: ADRs 1085, 2866,
2872, 2897; `doc/questions/Q1171`, `doc/questions/A1171`; ETSI TS 119 172-4 V1.2.1 (2026-02)
clauses 4.1, 4.2, 4.4.2 and Annex A.

## Context

The EU qualified level (ADR 2866) followed V1.1.1, and no ADR had chosen between the two versions
`doc/` holds. Review 2319 (finding G06) asked; the owner answered A1171 with option 1: V1.2.1
governs, `id-etsi-sarc-realTimeNotReq` is the default rule set and `id-etsi-sarc-realTimeReq` a
host choice. V1.2.1's clause 4.1 defines the two sets by the relying party's context, and
REQ-4.2-03 c) ii) gives each its maximum revocation freshness for the signing certificate: at most
24 hours for the first, at most 0 for the second.

## Decision

- `pdf_signature::trusted_list::Rules` is the two sets, `RealTimeNotRequired` by default. It travels
  with the trusted lists it is applied with — `Lists::under`, `Lists::rules` — because the rules are
  the rules for checking signatures *using trusted lists* and decide nothing where no list is
  supplied. That keeps the choice in the place hosts already supply (`TrustPolicy::lists`), adds no
  field to `TrustPolicy` (whose struct literals the owner's audit tests write), and crosses the
  confined protocol as one byte after the lists; an unknown byte is refused by the decoder, and a
  set the encoder does not know crosses as the default, the stricter. A refresh of the lists keeps
  the set.
- `verdict::level::determine` measures the freshness as ETSI EN 319 102-1 clause 5.2.5.4 step 2)
  does: material is fresh where issued after the best signature time less the maximum.
- Annex A item 1) b) defines each set as an arc of `id-etsi-SpCompliance`, which the annex never
  defines; two lines above it defines `id-etsi-sars-SpCompliance` as arc 1 of `id-etsi-sars`. That
  arc is read, so the identifiers are 0.4.0.191724.1.1.1 and 0.4.0.191724.1.1.2. This is a reading
  of a misprint, recorded as one.
- REQ-4.4.2-03 is void in V1.2.1, so ADR 2866's written reading of its silence is retired: the
  process goes from -02 to -05 (through -04) and the module says so.
- The scope text moves to V1.2.1 (ADR 4006); every REQ-4.2-03 citation is re-lettered to V1.2.1
  (old d) and e), the cryptographic items, are e) and f)).

## Consequences

The default level is decided as before for revocation; h) and d) (ADRs 4004, 4005) change it. No
host offers the 24-hour set yet: `viewer-host` and `viewer-ffi` construct lists with the default,
and a command-line flag or ABI entry to choose it is the remaining work. V1.2.1's new REQ-4.5-01 i)
— the report states the freshness of the revocation information used — is not built.
