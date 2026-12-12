# 6741 — A DeviceCMYK mark under overprint mode 1 is refused for the loss or for the state, and says which

Session 2817. Status: **accepted**. Context: ADRs 1978, 2518, 2541, 2747 and 2749 (whose second
decision this narrows); ADR 0187 on citing ISO 19005. Code:
`crates/pdf-archive-convert/src/supplied_cmyk.rs` (`prepare`, `OVERPRINT_MODE_ONE`,
`OVERPRINT_MODE_NOT_AUTHORISED`). Tests: `tests/archive/overprint_beside_a_default.rs`.

## The reading

ISO 19005-4 section 6.2.4.3 lets `DeviceCMYK` stand only under a device-independent `DefaultCMYK`,
a device-independent CMYK blending space then in force, or a current PDF/A output intent with a
CMYK destination profile; part 2's section 6.2.4.3 is the same less the blending space. Beside an
RGB intent the default is the one licence this conversion can write. ISO 32000-2 §8.6.5.6 then
makes every `DeviceCMYK` mark an `ICCBased` one, and section 6.2.4.2 of both parts forbids overprint
mode 1 for an `ICCBased` CMYK mark painted with overprinting on. So the default can be written
only with each governing state's mode at 0, and §8.6.7 makes that a press's change: ADR 1978's
loss `overprint-mode`, which ADR 2749 lets a profile authorise.

That leaves two different reasons for writing nothing: the loss is not authorised, or no rewrite
reaches the state (the content walk stopped short, the state is written inside a resource
dictionary, or the mark is blended in four components and the window would move). ADR 2749 gave
both one sentence, so a report could not say which stopped a file.

## Decision

- **Refuse by default, and say which reason holds.** `prepare` asks `under_a_default` whether every
  state can be reached before it asks whether the loss is authorised. Reachable and authorised: the
  modes are written 0, as before. Reachable and not authorised: `OVERPRINT_MODE_NOT_AUTHORISED`,
  which names the loss and `--authorise overprint-mode`. Not reachable: `OVERPRINT_MODE_ONE`, now
  saying the rewrite is not possible and why. Nothing written changes.
- **Not an outright class.** In this round's census the row stops seven real sources on its own at
  part 4. With `--authorise overprint-mode`, four of them are written and conform, two stay refused
  on the row for a state no rewrite reaches, and two move on to refusals of other rows.

## Consequences

- The report's decision is still `refused` with `not-built-yet`; only the sentence differs. Making
  the reachable case an `unauthorised` decision would move it from the outright ranking to the
  authorise-only one, and that is a change to the decision table, left for its own round.
