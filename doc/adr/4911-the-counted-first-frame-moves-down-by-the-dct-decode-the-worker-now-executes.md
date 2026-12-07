# 4911 — The counted first frame moves down by the DCT decode the worker now executes

Session 2588. Status: **accepted**. Context: ADR 4910 (`pdf-model` decodes `DCTDecode` in the confined
worker pool); ADR 2944 (`frame_kinstructions`, the first frame counted under callgrind "in this
program's own object"); `doc/checks/launch-path.toml`'s rule for a counted band (the observed range
widened by one per cent, rounded outwards); the habit that a counted floor that falls is read against
a build that held the band, function by function.

## What the gate read

`tools/state.sh launch` on the switched tree passed 47 of 49 figures. The two outside were both
`frame_kinstructions`, both below their floors: `Well-Tagged-PDF-WTPDF-1.0.pdf` at 32941.7 thousand
against 38068 to 38838, and `bug1815476.pdf` at 45282.6 against 62128 to 63385. Every clock of both
rows, time to first page included, was inside its band, and so was every other row.

## Why

Callgrind follows the program's process and not the worker it starts, and the figure is what the
program's own object executes. The `DCTDecode` frames on these two first pages are now decoded in the
worker, so their decode is no longer in the count. The clocks still see it, because the first page
waits for the worker's answer. `bug1815476.pdf`'s band comment already said this of the one image of
that page that was decoded in the worker before.

The reading, function by function: the copy of the tree that ADR 4910's A/B used, with the route
chosen by an environment variable, was built with `launch_path` and its first frame counted by hand
as `counted_kinstructions` counts it (a cleared environment, rayon at one thread). One child of each
route for each row, in thousands:

| row | in place | worker | difference | `zune_jpeg`'s functions in it | commands |
|---|---|---|---|---|---|
| `Well-Tagged-PDF-WTPDF-1.0.pdf` | 38482.9 | 32942.5 | 5540.4 | 5572.8 | 207 either way |
| `bug1815476.pdf` | 62809.0 | 45285.9 | 17523.1 | 17542.5 | 1522 either way |

In place, both rows read inside their old bands. The difference is the decoder's functions,
`decode_mcu_block`, the inverse transforms, the colour conversion and the upsamplers first. What is
left over goes the other way: the crossing adds 32.4 and 19.4 thousand instructions to the program's
own object, where the request is built and the answer read. Each page draws the same number of
commands through either route, so no image was lost.

## Decision

1. **Both `frame_kinstructions` bands move down by the decode**, re-taken by the file's own rule
   from four children of this tree's own `launch_path`: 32941.2 to 32941.3 thousand gives 32611 to
   33271, and 45283.7 to 45284.0 gives 44830 to 45737. That is the same width rule as the band it
   replaces. No band is widened.
2. **The counted figure keeps excluding the worker**, as it does for the script stage's worker
   (ADR 3934). The confined process cannot run under valgrind, and the first-page clocks time the
   decode where it now happens.
