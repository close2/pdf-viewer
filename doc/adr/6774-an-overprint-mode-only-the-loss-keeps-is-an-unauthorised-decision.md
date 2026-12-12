# 6774 — An overprint mode only the loss keeps is an unauthorised decision

Session 2821. Status: **accepted**. Context: ADR 6741 (whose consequence this carries out), ADRs
1978, 2262, 2518, 2747, 2749 and 3358. Code: `crates/pdf-archive-convert/src/supplied_cmyk.rs`
(`NotPrepared`, `prepare`), `prepare.rs` (`Prepared::cmyk_modes_unauthorised`),
`decision/colour_and_graphics.rs` (`cmyk_answer_under_part_four`). Tests:
`tests/archive/overprint_beside_a_default.rs`.

## Context

ADR 6741 split the part 4 `DeviceCMYK` row's refusal in two: no rewrite reaches the state, or the
loss `overprint-mode` is not authorised. Both stayed `refused`, `not-built-yet`. The second is not a
refusal by the standard's measure, and it is not a converter that owes something. It is a rewrite
that loses a named thing nobody authorised, which `Decision::Unauthorised` already says. Its place
in the ranking is after every refusal, and the report gives the flag for each loss (ADR 2262).

## Decision

- **Where every graphics state that sets mode 1 for a `DeviceCMYK` mark can be written 0 beside the
  default, and no page has to be photographed**, `prepare` returns its refusal together with the
  press the default would have stated. The part 4 row is then `Unauthorised`, with rewrite
  `supplied-default-cmyk` and losses `overprint-mode`, plus `press-assumed` where the press is the
  shipped or configured one. One decision is authorised whole or not at all.
- **A page that would be photographed keeps the refusal naming the loss.** That page's losses are
  known only once it is photographed, so the decision could not name every loss it costs.
- **A state no rewrite reaches keeps `OVERPRINT_MODE_ONE`'s refusal**, unchanged.
- **Part 2 is unchanged.** There the `DeviceN` default of ADR 4065 is the fallback where the
  `ICCBased` one is not prepared, and that row already decides on its own loss.

## Consequences

Nothing written changes. With `--authorise overprint-mode` the same four outputs as under ADR 6741
are written. In round 2817's census sources, six real files at part 4 move from `refused` to
`unauthorised` on this row. Four of them are written under the flag, and two stop on other rows.
Two stay refused for a state no rewrite reaches.
