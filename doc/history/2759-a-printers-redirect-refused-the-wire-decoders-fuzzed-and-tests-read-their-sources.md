# 2759 — A printer's redirect refused, the wire decoders fuzzed, and tests read their sources

2026-12-10, `pdf-viewer-lane6`, branch `round-2759` (274c03679). The audit lane: queue Q019's
2307-S07 (with S08), 2307-S12, 2308-T02, T01 and D01, each re-verified open on this base.

- **S07, S08** (ADR 6277): `Printer::send` posts `ipp`'s encoding through a `ureq` agent built as
  `submit`'s is — no redirect, one timeout, the answer read to `ANSWER_LIMIT` (1 MiB, a choice).
  `ipp` loses its `client` feature. Test first: a `302` reached a second listener and hung a minute.
- **S12** (ADR 6278): six targets — `sandbox_response` (through a new `#[doc(hidden)]`
  `pdf_sandbox::decode_response`), `media_wire`, `transport_frame`, `sound_wire`, `font_request`,
  `script_request` — each seeded, in `seeds.sh` and `doc/verify.md`. `Host::next_header`'s
  interleaving is not reached: it is bound to a live child and its pipes.
  300 to 600 s each at verify.md's lengths: no decoder fault. `sound_wire`'s NaN `==` was the
  target's own, compared by bytes now.
- **T02** (ADR 6280): `every_table_is_its_afm_file` reads all fourteen Core 14 AFMs both ways;
  the pdf.js-number and URW-clone tests are gone. It quotes Table 109, not §9.6.2.2's struck
  `shall` (Errata Collection 3).
- **T01** (ADR 6280): `tools/cmyk-profile-derivation.py` (a Sonnet helper, written apart from
  `icc.rs`) evaluates the profile from ICC.1, ISO 18619 and IEC 61966-2-1. Six patches equal the
  old numbers; black's red is 27.509, so ±1 there and exact elsewhere.
- **D01** (ADR 6279, Q2260): `CMYK_CORNERS` now says its numbers were read off poppler, mupdf and
  Ghostscript and are a choice; even cyan is not `#00AEEF`. Re-deriving from a named press is
  asked. Nothing draws differently.
No owner audit file edited. §8.6.4.4, 8.6.5.5, 8.6.5.9, 9.6.2.2, 10.3.1 stay `implemented`.

**Plants.** S07: the `302` test failed on the old client. T02: Helvetica `space` 279 failed.

**Gates.** `final.sh`, `-p pdf-font -p pdf-colour -p pdf-sandbox -p viewer-host`, with fuzz check,
fuzz fmt and clippy and the Windows lint: fmt 0, clippy 0, bins 0, nextest 0 (1501 passed,
5 skipped; audit-diff failed 0, expected 0), doc 0, conf 0 (537), fuzz 0, fuzz_fmt 1, fuzz_clippy
0, windows 0. `fuzz_fmt` is `fuzz/fuzz_targets/xps_read.rs` alone, unformatted on main; not a lint
edit this round may make. Conformance's stamps named three stages, re-read whole and stamped:
the page walk's 3 (unchanged), the glyph walk's 4 (the AFM files named) and its whole walk.

**Trap.** A quotation can be retired by an erratum: the `shall` the T02 test first quoted is
struck, and only the ledger's note said so.

**Left, in order.** (1) Q2260's answer, then the corners re-derived as their own round. (2) A
seam for `Host::next_header` so its interleaving can be fuzzed. (3) 2307-S09 (`ipp`'s `as u16`).
(4) `xps_read.rs`'s format.
