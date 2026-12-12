# 6798 — The `DeviceN` default costs the overprint mode of the marks it answers

Session 2824. Status: **accepted**. Context: ADR 4065 (the `DeviceN` default as `cmyk-by-formula`,
whose route past a walk a bound stopped this withdraws), ADRs 1978, 2262, 2749, 3358, 6741 and 6774.
Clauses: ISO 32000-2 §8.6.5.6, §8.6.7, §11.7.4.3; ISO 19005-2 sections 6.2.4.2 and 6.2.4.3. Code:
`crates/pdf-archive-convert/src/prepare/colour_and_graphics.rs` (`modes_under_device_n`,
`DefaultCmyk::modes_lost`), `decision/colour_and_graphics.rs` (`cmyk_answer_under_part_two`),
`decision.rs` (`Loss::OverprintMode`'s sentence). Tests: `tests/archive/overprint_beside_a_default.rs`,
`a_device_cmyk_page_under_part_two_gets_the_devicen_default`.

## Context

At part 2, where the `ICCBased` default is not prepared, the `DeviceN` default of ADR 4065 answers
the `DeviceCMYK` row as the loss `cmyk-by-formula`. One case where it is not prepared is ADR 6774's:
a state setting overprint mode 1 that could be written 0, with nobody authorising `overprint-mode`.
There the row named `cmyk-by-formula` alone. Round 2821 asked whether it should name both flags.

## The reading

§8.6.5.6 uses a default colour space "instead of the device colour space", so under the `DeviceN`
default the mark is painted in the `DeviceN` space. §8.6.7 confines non-zero overprint mode to
painting where the current colour space is `DeviceCMYK`. The default names all four process
colourants, so on a press a zero component paints out the ink beneath it, which mode 1 left alone.
That is the loss `overprint-mode` (ADR 1978), reached by another route than writing the state 0.
Section 6.2.4.2 does not bind a `DeviceN` mark, so the output still conforms. It is the same loss,
and one decision is authorised whole or not at all (ADR 2262).

§11.7.4.3's special blend mode composites a `DeviceCMYK` mark by the mode inside a group blending in
four components, and a `DeviceN` mark with every component it names. There, this reader's window
would move. ADR 2749 refuses the same case for the `ICCBased` default.

## Decision

- **Where a `DeviceCMYK` mark painted with overprinting on under mode 1 is answered by the `DeviceN`
  default, the row names `cmyk-by-formula` and `overprint-mode`.** A mark whose state the file's own
  `ICCBased` marks already have written 0 is excepted: that state's loss belongs to the other row.
- **Inside a group blending in four components the `DeviceN` default is refused**, by name.
- **Past a walk a bound stopped it is refused too**, since the walk cannot say there is no such
  mark. This withdraws ADR 4065's route for that case.
- `Loss::OverprintMode`'s sentence names both routes.

## Consequences

Authorising `overprint-mode` alone now writes such a file by the `ICCBased` default, which costs
less. The `DeviceN` route under both flags is left for a state no rewrite reaches. Re-run over the
eight round 2817 census sources unauthorised on `cmyk-by-formula` at 2b: six now name both flags,
and two are refused for a mark blended in four components. One of the six, written with both
flags, takes the `ICCBased` default, loses `overprint-mode` alone, and veraPDF 1.30.3 passes it.
