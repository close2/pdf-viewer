# 2359 — The EU level is judged by ETSI TS 119 172-4 V1.2.1

A clause round on `doc/questions/A1171` (option 1), in `pdf-viewer-gwg`.

- **The text.** V1.2.1 was already held at `doc/` (a link to the main checkout's ignored PDF);
  `tools/spec-md.py` read it, and V1.1.1 beside it, into ignored `doc/md/` for the comparison.
  `doc/third-party-data.md` records the file and its hash.
- **Rule sets (ADR 4003).** `trusted_list::Rules`: `realTimeNotReq` (freshness 0) by default,
  `realTimeReq` (24 h) a host's choice carried on `Lists::under`, across the confined protocol and
  through a refresh. Freshness measured as EN 319 102-1 clause 5.2.5.4 step 2).
- **h) (ADR 4004).** `TOTAL-PASSED` needs a signed `signing-certificate(-v2)`. ADR 2866's fixture
  states none and is now the h) case; a `-cades` fixture (a new root and signers made with `openssl`, their keys not
  tracked) carries the passing and the 24-hour cases.
- **d) (ADR 4005).** `trust::EndEntityAnchors::Unconstrained`: an end-entity target that is an
  anchor is a path of no certificates; set for clause 4.2's run and the listed run only.
- **Scope text (ADR 4006)** is V1.2.1's, markers `[i.2]`/`[i.1]` kept; REQ-4.4.2-03's reading is
  retired (void); REQ-4.2-03's crypto items re-lettered d)/e) → e)/f) in source, `notes` strings,
  `doc/todo/77` and the ledger note.
- **Quotations.** V1.1.1's sentence on freshness zero was quoted at two sites against ADR 1085;
  both paraphrased. A Sonnet census found every other citation unchanged.
- **Failing first.** With the three builds disabled, exactly the four new tests failed;
  the scope test failed before `Scope::text` moved.
- **Left.** REQ-4.5-01 i) (report the freshness used); a host control for the 24-hour set
  (`viewer-host` flag, `viewer-ffi` entry); d) for directly listed TSUs and responders.
- **Habit.** ETSI text is never quoted outside `Scope` (ADR 1085): a brief's "verbatim quotation"
  of an ETSI clause means a paraphrase to re-check, not a quote to update.

**Gates.** fmt 0; clippy `-D warnings --all-targets` 0 over pdf-signature, pdf-pki, viewer-core,
viewer-confined and conformance; fuzz `cargo check --bins` 0; sandbox 0; nextest `--lib --bins
--tests` of those five 2065 of 2068 passed on the first run, the three failures this record's paths
and Gates paragraph and a ledger test name, fixed and re-run 0; conformance 0; rustdoc
`-D warnings --document-private-items` 0 for pdf-signature, viewer-core and viewer-confined.
