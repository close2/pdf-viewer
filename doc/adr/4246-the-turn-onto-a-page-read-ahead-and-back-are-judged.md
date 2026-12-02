# 4246 — The turn onto a page read ahead, and the turn back, are judged

Session 2452. Status: **implemented**. Context: ADR 4229 (the two figures, printed and not judged
until bands were taken), ADR 2662 (clock bands are a machine's, under `doc/checks/machines/`),
ADR 1969 (the rule: the smallest reading × 0.85 to the largest × 1.20, rounded outward), ADR 2741
(a reading the gate declines to judge sets no band).

## Decision

**`turn_ahead_ms` and `turn_back_ms` are row keys of the launch gate**, read from the machine's
file beside `turn_ms`, and each is judged against its band as `turn_ms` is: the child's own figure,
from the child whose `turn_ms` is the row's figure, so the three are one sitting's. They carry no
scheduling of their own, so no processor wait is taken off them. A child that prints neither is a
complaint, where it was silence.

**This machine's bands are taken by the existing turn bands' method**: six runs of the launch gate
on 2026-12-02, each its own `--clock` hold, the gate's own "judged" readings kept and those it
declined (one run under load, for EC3) left out, ADR 1969's rule over what is kept:

| row | `turn_ahead_ms` readings | band | `turn_back_ms` readings | band |
|---|---|---|---|---|
| BPC | 9.521, 11.942, 8.689, 9.531, 8.153, 8.682 | 6.93 .. 14.4 | 4.694, 5.895, 6.486, 4.767, 4.689, 5.633 | 3.98 .. 7.79 |
| WTPDF | 11.144, 11.801, 14.817, 11.274, 11.146, 10.228 | 8.69 .. 17.8 | 3.941, 4.034, 4.312, 3.854, 3.83, 3.865 | 3.25 .. 5.18 |
| EC3 | 8.465, 10.637, 10.765, 9.002, 9.751 | 7.19 .. 13.0 | 8.794, 7.683, 6.925, 8.542, 7.183 | 5.88 .. 10.6 |

The same six runs read `turn_ms` inside its band each time (BPC 10.0 to 11.1 ms, WTPDF 11.4 to
13.6, EC3 13.0 to 13.2 where judged), so the turn that is not read ahead did not move.

**The two other machines' files state `none`** for both, saying why: no run of the gate has been
made there since the figures were judged, and a band is taken by running the gate on the machine.

## Consequences

- A read ahead that stops saving shows as `turn_ahead_ms` out of its band, and a page left that is
  no longer kept as `turn_back_ms` out of its band.
- `tools/bands.py` reads both from the gate's `ratchet:` lines as it reads `turn_ms`. A retake
  takes its row keys from the first machine directory (`llvmpipe-vulkan`), which states `none`, so
  a retake here would write `none` for both until that directory is re-taken or the template is
  this machine's own; that is the next change to `tools/bands.sh`, not taken here.
- EC3's turn back is no quicker than its forward turn onto a page read ahead: its turn is mostly
  the device's encode (ADR 4227's table, 18.5 of 27.2 ms), which neither a page read ahead nor a
  page kept removes, so its two figures sit together.
