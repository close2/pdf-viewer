# 4187 — An image drawn differently on screen and paper keeps the window's, at the loss `printed-rendition`

Session 2438, an archive round. Status: **implemented** (`pdf-transform`: `archive/shown_alternates.rs`,
`Shown::printed_differs`, `Loss::PrintedRendition`, `Authorisations::printed_rendition`, the
`ImageAlternatesAndOpi` arm of `decide`, a `CONDITIONAL` row; `doc/profiles/as-shown.toml`,
`state-every-loss.toml`). Amends ADR 4143's refusal. Clauses: ISO 32000-2 §8.9.5.4 (Errata Collection 3
Issue #79); ISO 19005-2 sections 6.2.8.1 and 6.9, ISO 19005-4 sections 6.2.7.1 and 6.9.

## Context

ADR 4143 writes the alternate this viewer drew at the base image's object where screen and paper drew the
same one, and refused by name where they differ: §8.9.5.4's step c) draws the `DefaultForPrinting`
alternate in print only, and a print event can turn a group on that step d) reads. ISO 19005 removes
`/Alternates`, so one object holds one image and one rendition goes whichever is kept. By the owner's
stance — the elegant remedy first, else a stated loss — the refusal becomes a loss.

## Decision

**The window's rendition is kept, and that follows from the target, not from a preference.** ISO 19005-2
section 6.9 has a conforming reader render a file in the default state the `D` configuration sets, absent
instructions to the contrary, and forbids the `AS` entry through which a configuration changes for
printing; ISO 19005-4 section 6.9 keeps the entry but has a conforming processor ignore it. A PDF/A file
is therefore drawn alike on screen and on paper, in the default configuration's state, which is the state
the window shows at rest. The archive's one image is the one that state draws in the source: the alternate
step d) drew, or the base where it drew none. What is lost is the image the source printed in its place.

- `shown_alternates::prepare` no longer fails: it writes the window's alternate where there is one and
  sets `printed_differs` where any image printed otherwise.
- The row is `Decision::Authorised`/`Unauthorised` with the loss `printed-rendition`, refusable like every
  loss. `as-shown` takes it (the window never showed the printed image), `state-every-loss` states it on
  the appended page, and `as-if-printed` and the stricter profiles stop: what this archive keeps is the
  window's, so it is not inside a print's bound.

## Consequences

`tests/archive/shown_alternate.rs`: the screen-red, print-green fixture is unauthorised by default and,
authorised, writes red, which the archive draws on screen and in print; the screen-base, print-green
fixture keeps the base at the same loss. veraPDF 1.30.3 passes both outputs at `--flavour 2b` and `4`.
No corpus document carries `/Alternates`, so the robustness reach is nil.
