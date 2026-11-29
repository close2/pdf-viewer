# 4012 — The real-time rule set is a word every host takes

Session 2361, a clause round. Status: implemented. Rows: §12.8.3.4.5. Context: ADRs 2156, 4003;
`doc/questions/A1171`; ETSI TS 119 172-4 V1.2.1 clause 4.1 and REQ-4.2-03 c) ii).

## Context

ADR 4003 built the two applicability rule sets and carried the choice on `Lists::under`; no host
offered it, and the owner's A1171 asked for `id-etsi-sarc-realTimeReq` "as a host choice".

## Decision

`--real-time-revocation` is one more of `viewer_host::ReaderWords`, so every window takes it, and
`Trusting::policy` applies the chosen set to the lists it reads — on a refresh as at launch, because
the refresher reads the same `Trusting`. `--accept-phased-out-suites` (ADR 4011) is read beside it.
Each is a flag with no value, `false` by default, and each has a `viewer-host` `Words` setter, a
`viewer-ffi` `Stated` setter and an ABI entry, `quorra_settings_real_time_revocation` and
`quorra_settings_accept_phased_out_suites`, declared in `quorra.h`, bound in
`Quorra.Interop/Native.Window.cs` and called by the C program; the entry-point count is 399.

## Consequences

The session ABI (`quorra_session_*`) still constructs its lists at the default set; a session host
that wants the 24-hour set has no entry for it yet.
