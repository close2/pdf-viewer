# 4146 — A grey moved to the press's black is the named loss `grey-as-the-press-black`

**Its condition is narrowed by ADR 4188** (the survey records a soft mask's blending space; the loss is stated only where a grey moves).

Session 2427, an archive round. Status: **implemented** (`pdf-transform`: `Loss::GreyAsThePressBlack`,
`Authorisations::grey_as_the_press_black`, `default_gray::moves_grey`, the `GreyUnderAnyIntent` arm of
`decide`, two `CONDITIONAL` rows; `doc/profiles/as-if-printed.toml`, `state-every-loss.toml`). Settles ADR
4066's "Not settled". Context: ADRs 2708, 2712, 4066. Clauses: ISO 19005-2 and ISO 19005-4 section 6.2.4.3.

## Context

ADR 4066 withholds the `/DefaultGray` of the window's grey beside a CMYK intent this conversion adds where
grey may composite in four components, or where the survey could not walk the content to its end. The
intent alone then answers the grey rows, and a conforming reader (and this one) draws every `DeviceGray`
as the press's black ink: `0 g` text outside such a group moves from black to the ink's dark grey. That was
said in a `Stated` sentence, which no profile can refuse.

## Decision

By the owner's stance — the elegant remedy first, else a stated loss — the moved grey is a loss. Where
the intent is one beside which a default is prepared and the default was withheld for any reason but
"nothing draws in `DeviceGray`", the grey rows are `grey-as-the-press-black`. Its sentence says "wherever
there are any": the survey cannot tell a grey inside a soft mask's group from one on the page, so the loss
may be stated where every grey is inside a group and nothing moved. Over-stating is preferred to a silent
move; narrowing the condition needs the survey to record a mask group's blending, which is later work.

- `as-if-printed` answers both rows `discard`: a print on that press draws the grey as its black ink.
- `state-every-loss` states it on the appended page; `as-shown` and the stricter profiles keep the stop
  (the window's grey changed).

## Consequences

`drawn_through_the_intent.rs`'s grey-in-a-CMYK-mask fixture is refused by default and converts with the
loss authorised. `colour_and_graphics::GREY_AS_THE_PRESS_BLACK` is deleted; the loss's sentence replaces it.
