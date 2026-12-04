# 4421 — A print job is native XPS written from the print display list, and the raster is the fallback

Session 2519. Status: **accepted**. It revises RFC 0017 §3.8 as `doc/questions/A1762` asks, and
amends ADR 4339 point 3. Context: RFC 0017 §3.3 and §3.5; ADRs 4337 to 4340; ECMA-388 (XPS 1.0,
first edition, June 2009).

## Context

RFC 0017 first sent every page as the oracle's raster in PNG bands, because a raster cannot
differ from the oracle. The owner, A1762: "I would prefer no rasterization but using the XPS API
"correctly". the proposed pipeline would only be a fallback, or if the user explicitly asked for
rasterizing." XPS has paths, glyph runs, images, gradients, opacity and opacity masks (ECMA-388
sections 11 to 14), and one composition rule, the painter's model with alpha (section 18.5).

## Decision

1. **The XPS writer reads the print display list**, the one `Query::PrintPage` returns under
   `Purpose::Print` (ADR 4339 point 1). It never reads the document. Every decision a window makes
   for print is therefore already made when it writes, and a field the list holds is a field the
   package holds.
2. **Each list construct is exact, constructed or a fallback**, by RFC 0017 §3.5's table. A
   constructed row has its own ADR (4422 to 4426), which states the construction and its bound.
3. **A fallback is the oracle's raster of that element, that region or that page only** (ADR
   4427), and the report names it. The whole document as a raster is `--raster`, the reader's
   request.
4. **`print-job` writes the package as bytes on any system; `print-windows` loads them with
   `IXpsOMObjectFactory::CreatePackageFromStream` and adds their pages through the Print Document
   Package API's `IXpsOMPackageWriter`.** The bytes check 3 reads on Linux are the bytes Windows is
   given.
5. **No byte of the document crosses into `print-windows`.** Fonts are rebuilt from outlines (ADR
   4422) and images re-encoded from samples (ADR 4426). Windows' font and image parsers run outside
   this tree's confinement, and principle 3's "Untrusted input never reaches unsafe code" extends to
   code this tree does not own.

## Consequences

- On an XPS queue the printer, not `render-cpu`, rasterises our vectors. ADR 4339 point 3's
  "admitted only page by page, where ADR 4340's comparison shows its output matches the oracle's"
  becomes ADR 4428's two-sided check 3: our own read-back equals the oracle, and Windows' rendering
  equals it within a stated tolerance and holds every field value.
- The spool is counted before sending, not predicted, except on a v3 queue, where XGC may flatten
  (RFC 0017 §3.3); there `--max-spool` reads the predicted flattened area.
- The raster route of the earlier proposal stays whole as `--raster` and as the per-page fallback.
