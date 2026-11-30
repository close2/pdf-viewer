# 4121 — `xfa_filled_imm1344e`'s memory band is restated from the gate's own figure

Session 2421. Status: **accepted**. Restates one band in `doc/checks/launch-path.toml`, the
`peak_anon_mib` of the `xfa_filled_imm1344e.pdf` row, by that file's allocation rule. Context:
ADRs 1902, 2667, 2730, 3957, 4099, 4119, 4120.

## The figure

The band was 1.0 .. 3.0, taken on 2026-11-06 from five runs that read 1.45 to 2.50 MiB, before
ADR 3957 made the gate's figure the median of nine memory children. It was re-taken on 2026-11-30
in the gate's own unit. This was the release build of ADR 4119's tree, the memory child
`first-page-device-first+small-pages` with its huge pages off in every child (`small_pages=1`), and
nine children a figure, seven figures at one-minute loads of 29 to 44. Two of them were ADR
4119's sittings, interleaved with the read's arm, and five were taken alone. The figures were
1.93, 1.88, 2.14, 2.08, 2.23, 2.41 and 2.32 MiB, and the children 1.30 to 3.48.

## The band

The allocation rule is the observed range widened by a tenth on each side, rounded outwards to
half a mebibyte. On 1.88 .. 2.41 that gives **1.5 .. 3.0**. The ceiling is unchanged and the floor
rises by half a mebibyte. No figure moved out, and nothing was widened.
The counted gate run afterwards, at a load of 25, read 2.742 MiB inside it.

## The read's share, for the round that wires it

Nothing reads this form's XFA on the launch path (ADR 4120), so the band is the unread path's. The
same children with the read forced read 7.64 to 10.45 MiB, and the read's share is 7.3 to 7.6 at
the sittings' medians. By the same rule that is a band of 6.5 .. 12.0 for the day a generated page
one reads it. That round re-takes the band on its own tree, because sharing the open's `Document`
moves the figure.
