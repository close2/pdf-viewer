# 4447 — The XPS writer and its reader share one vocabulary of canvases, and the reader takes nothing else

Session 2523. Status: **accepted**. RFC 0017 §3.5 and §6's phase 2, first round; ADRs 4421 to 4428.

## Context

ADR 4428 point 1 asks the package to be read back on Linux and drawn by `render-cpu` beside the
oracle. ECMA-388 lets one picture be written many ways — a clip as an attribute or a property
element, a colour's alpha in its digits or in an `Opacity`, a group as a canvas with or without one —
and a reader that accepted every way would be an XPS consumer, which nobody asked for and which
would hide a writer that drifted from the list.

## Decision

1. **`print-job` is its own crate with one responsibility: the print display list into XPS and
   back.** It depends on `pdf-render`, `render-cpu` (fallbacks, check 3) and `raster-compare`, and
   on no document type; opening a document and planning sheets stay in `viewer-core` and
   `viewer-host` until the silent job is built, when the crate that drives a job takes them.
2. **One root canvas per page** maps ISO 32000-2's default user space onto ECMA-388's page units
   (`RenderTransform` 4/3, 0, 0, −4/3, 0, height) and carries the content clip; every number below it
   is the list's own `f32`, written in the shortest form that reads back as the same bits.
3. **Canvases mean one thing each.** A canvas with a `Canvas.Clip` is one link of a clip chain, held
   open across the commands that share it; a canvas with an `Opacity` — written even when it is 1 —
   is an isolated `Normal` group, whose elements start a fresh chain; a canvas with only an
   `OpacityMask` wraps the one masked element. A soft mask is a `VisualBrush` whose `Viewbox` and
   `Viewport` are both the page, so its commands stand at the page's own scale.
4. **A colour is `#FFRRGGBB` and its alpha the path's `Opacity`**, a number: section 14.1 multiplies
   an element's alpha as the colour's own would for a path only filled or only stroked, and a number
   does not round the list's alpha to 256 levels.
5. **The reader takes only that vocabulary** and refuses any other element, attribute, entity or
   colour form by name. Where ECMA-388 leaves a choice to its consumer it reads the writer's
   assumption: images smoothed (section 18 states no filter), groups isolated and non-knockout.
6. **Every construct the exact rows do not cover is a region this round** — RFC 0017 §3.5's
   constructed rows included, until each is built — and a top-level command any part of which needs
   one becomes the oracle's raster of the list through it, so no fallback is ever split from its
   backdrop (ADR 4427's *element* size waits for the gradients, the first construction that needs it).
7. **The PrintTicket is Microsoft's Print Schema** (ECMA-388 section 9.1.9: its format "is
   implementation-defined"), with Table 147's `/NumCopies` and `/Duplex` as `JobCopiesAllDocuments`
   and `JobDuplexAllDocumentsContiguously`, attached to the fixed document sequence.

## Consequences

The read-back is a check on the writer and nothing more: a package another producer wrote is
refused, and Windows' reading of ours is ADR 4428 point 2's. The writer's markup is larger than it
must be (an `Opacity="1"` per group, a canvas per clip link), which the samples' package sizes in
record 2523 price.
