# 4422 — Text is a glyph run over a font rebuilt from the oracle's outlines

Session 2519. Status: **accepted**. A construction of RFC 0017 §3.5; ADR 4421 point 5.

## Context

The print display list holds glyphs as outlines (`pdf-model`'s `content/text/paint.rs` fills and
strokes them; Type 3 glyph procedures run as ordinary commands). It holds no font program and no
glyph identifier. ECMA-388 section 9.1.7: "OpenXPS Documents MUST support the OpenType font format
(ISO/IEC 14496-22:2007), including TrueType and CFF fonts", and a `<Glyphs>` element names its font
by `FontUri`, chooses glyphs by `Indices` and positions them by advances "in hundredths of the
font em size", "the exact unrounded origin of the subsequent glyph" (section 12.1.3). A PDF's own
font is often a bare CFF, a Type 1, or a symbolic TrueType with no usable `cmap`, none of which
XPS takes as it is; and passing it on would hand a document's bytes to Windows' font parser.

## Decision

1. **Each PDF font a page draws with becomes one OpenType font this tree writes**: a `CFF ` table
   whose charstrings are the cubic outlines `render-cpu` fills, in the glyph space the interpreter
   used, with no hints; `hmtx` advances from the widths the interpreter placed; a `cmap` only where
   the text layer gives one Unicode value per glyph. It is subset to the glyphs the job uses and
   obfuscated as ECMA-388 section 9.1.7.3 requires.
2. **The display list gains a provenance side table, not a second list**: for a fill or stroke that
   is a glyph, the font key, the glyph key and the text-layer span (ADR 4341). It is filled only
   under `Purpose::Print`, so the screen's launch and turn paths do not carry it; the round that
   builds it measures the launch walk to show so.
3. **Mode 0 is a `<Glyphs>` fill**, with the text matrix, horizontal scaling and rise as its
   `RenderTransform` and `UnicodeString` from the text layer. **Modes 1, 2, 5 and 6 add the glyph's
   outline as a `<Path>` stroke** (ECMA-388's `<Glyphs>` has a fill and no stroke). Clip modes
   become `Clip` geometry (ADR 4423). Type 3 glyphs are their commands in a `<Canvas>`.
4. **Until the font rebuild exists, glyphs are paths**: each distinct outline is one `PathGeometry`
   in the page's resource dictionary (ECMA-388 section 14.2), referenced per use with its
   transform. That is exact geometry, and section 18.2's 10 000 resources per page bound it; it
   loses only the text of the printed output, which check 1 then reads from the provenance table
   instead of from `UnicodeString`.

## Consequences

- A consumer's hinting cannot move a glyph, because the font has no hints; at 300 to 600 dpi the
  oracle draws unhinted outlines too.
- "Microsoft Print to PDF" output keeps its text, so check 1 can run on what Windows produced
  (ADR 4428).
- A font the oracle substituted (A837's substitute face) is rebuilt from the substitute's outlines,
  which are the ones drawn; nothing names the original font as present.
