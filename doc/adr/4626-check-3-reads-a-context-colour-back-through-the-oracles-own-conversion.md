# 4626 — Check 3 reads a `ContextColor` back through the oracle's own conversion

Session 2549. Status: **accepted**. ADR 4618 point 4; ADR 4428; ECMA-388 section 15.2 [M8.16],
[M8.17].

## Context

ADR 4618 point 4 expected the read-back of a `ContextColor` to cost a bound beyond
`check::LEVEL_BOUND` "plus the profile's own rounding". ADR 4625 marks a colour only where the
oracle converted it by `Compositing::Device` under `Rendering::compensating`, with no other
parameter of the conversion in play.

## Decision

1. **The reader converts by the same function.** `print_job::xps::read` parses a `ContextColor`'s
   profile part with `pdf_colour::icc::Profile::parse`, holds each channel to the unit interval
   [M8.16], requires one float per channel [M8.17], and paints it through
   `Conversion::new(Compositing::Device, Rendering::compensating())` — the arithmetic the oracle ran
   on the same bytes and the same `f32` components, which the writer states in Rust's shortest
   round-tripping decimal. The colour read back is the oracle's exactly, so `LEVEL_BOUND` stays
   derived and unchanged, and `print-job`'s `native_colour` test holds the equality.
2. **A part is read as a profile only where this writer made it one**: its name ends `.icc` and the
   content types part gives that extension `application/vnd.ms-color.iccprofile`.
3. **The printed page on Windows is compared by an evidence bound.** `printed_check` reads each
   marked `ICCBased` fill's centre on the original and the printed page and fails past
   `COLOUR_BOUND`, eight levels a channel: the consumer's colour management, not this tree,
   converted the printed colour, which ADR 4428 makes evidence about the consumer.

## Consequences

The read-back parses document profile bytes in the host process: `pdf-colour` is safe Rust under
`#![forbid(unsafe_code)]` with its own bound on a profile's size, as the oracle's own conversion
already was in the confined interpretation. The Windows bound is a choice, recorded as one.
