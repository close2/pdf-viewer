# Q1388: Does a rich media video show a controller bar, and what decides it?

Asked by round 2391 (review `doc/reviews/2391-fix-verification-yesterday-audit.md`, finding
`2391-Y07`). This blocks nothing: fix group G3 takes its other findings first.

## The situation

Table 338's `/Toolbar` says "a toolbar should be displayed when the annotation is activated", and
§13.7.2.2.5 says of it: "The visibility of the Toolbar is specified, and it will only take effect if
the RichMediaConfiguration subtype is 3D". ADR 3866 (round 2291) reads `/Toolbar` as a `Video`
configuration's controller bar (`crates/pdf-model/src/media/rich_media.rs`, `present`). Because the
entry defaults to false, a video that states nothing plays with no controller bar.

The clause therefore says nothing about a video's controls: whether one is drawn is a choice this
program makes, and today it is presented as though Table 338 decided it.

## The options

1. **A video always shows its controller bar** while it plays, whatever `/Toolbar` says, written down
   as a choice. The round's recommendation: the reader can always stop or seek what a document starts.
2. **A video never shows one**; the reader's own keys and the context menu control it.
3. **Keep reading `/Toolbar` for video**, and record ADR 3866's reading as a choice beyond the
   clause rather than as what Table 338 says.
