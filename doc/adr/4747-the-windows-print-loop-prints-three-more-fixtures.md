# 4747 — The Windows print loop prints three more fixtures

Session 2566. Status: **accepted**. ADRs 4570, 4710, 4725, 4746; records 2560, 2562.

## Decision

Each is printed in CI's `print-windows` job, with what it must show:

- **`type3-iccbased.pdf`**, under `--native-colour`, through `printed_check`: the page within the
  structural bound, no image, and every marked fill within the colour bound — glyph `b`'s two fills
  sent under the profile as paths, the `a`s' run in the oracle's sRGB (ADRs 4570, 4725).
- **`pattern-text.pdf`**, under `--native-colour`, through `printed_check` with the line as its new
  `TEXT` argument: the page within the bound, no image, and the printed page's text holding "Under
  its own profile", white space aside — the runs ADR 4746 fills with a gradient brush printed as
  text.
- **`multiplied.pdf`**, under `--no-fallback`: status 5 and a `refused: fallback:` line, nothing
  spooled (ADR 4710).

`printed_check` takes an optional `TEXT` after `COPIES`, failing where the printed text lacks it.
