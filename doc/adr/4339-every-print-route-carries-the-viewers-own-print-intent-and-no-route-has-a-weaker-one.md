# 4339 — Every print route carries the viewer's own print intent, and no route has a weaker one

Session 2504. Status: **accepted**, and amended in session 2519 by ADR 4421 (the section below). It binds RFC 0017's library, its executable and its C ABI to
what RFC 0004 built for the windows. Context: RFC 0004 §4 (the print intent); ADRs 1179, 1180, 1203
and 1204; ADR 3910 (the spool carries no invented mark); ADR 4337 point 1.

## Context

A windowless printer is a new caller of interpretation. It would be easy to write it against
`pdf-model` directly, without `viewer_core`'s open document and view state. That would be a
second print path, and it would differ from the windows' wherever `viewer_core` decides something
for printing. The pdfium defect of ADR 4337 was a second path of exactly this kind.

## Decision

1. **The library opens a document as a `viewer_core::Viewer` does**, holds a view state, and asks
   `Query::PrintPage` for each sheet after `Command::Print` is granted. Everything RFC 0004 §4
   lists is therefore the same, by construction rather than by a parallel copy:
   - §8.11.4.5's `Print` event, applied over the current states of the optional content groups and
     reverted when the job ends;
   - Table 167's flags read for print (ADR 4337);
   - §12.5.6.22's `/FixedPrint` matrix against the paper the job prints on;
   - the print boundary (`Page::render_for_printing`);
   - field values from the view state (ADR 4338);
   - §7.6.4.2's Table 22 bits 3 and 12 at the reader's four levels, through
     `restriction::asserted`.
2. **The silent mode has no dialog, so Table 147's print entries become the job's defaults.** §12.2
   states `PrintPageRange`, `NumCopies`, `Duplex`, `PrintScaling` and `PickTrayByPDFSize` as
   what a dialogue opens with. A silent job is a dialogue nobody changed, so these entries are the
   job unless a command-line option or the C caller states otherwise. `viewer_host::printing::Defaults`
   already reads them, and the library takes them from there.
3. **The page is drawn by `render-cpu`**, the correctness oracle, at the resolution
   `viewer_host::printing::scale` gives the printer's reported resolution. A route that sends
   something other than that raster (a vector GDI or XPS rendering, RFC 0017 §3.5) is admitted only
   page by page, where ADR 4340's comparison shows its output matches the oracle's. It is never the
   default because it is smaller.
4. **The transport carries no mark of its own.** ADR 3910's rule for the spool is extended to every
   route: a band, a tile, a PWG Raster page or a GDI bitmap is the oracle's raster and nothing else.
   The only marks this program places are the cell placement of n-up and scaling, which are already
   `viewer_host::printing::placed` (ADR 1203).

## Consequences

- The library links `viewer-core` and `viewer-host`. A printer that prints differently from the
  window cannot exist, and the tests that hold the windows' printing also hold the library's.
- A dynamic XFA form, a refused annotation or a lost field is the same loss in the window and in
  the library. The library differs only in what it does with the loss, which is ADR 4337 point 5's
  silent default.

## Amendment, session 2519: the XPS route

`doc/questions/A1762` made native XPS the route (ADR 4421). It carries this ADR's print intent
because it is written from the same thing:
- **Point 1 holds unchanged.** The XPS writer reads `Query::PrintPage`'s display list under
  `Purpose::Print` and nothing else, so §8.11.4.5's `Print` event, Table 167, `/FixedPrint`, the
  print boundary, the view state's field values and Table 22's bits are decided before it writes.
- **Point 2 holds unchanged**, and Table 147's entries also become the package's PrintTicket
  (ECMA-388 section 9.1.9): copies, duplex and paper.
- **Point 3 is replaced.** The page is the display list as XPS, mapped by RFC 0017 §3.5; `render-cpu`
  draws only fallback elements, regions and pages (ADR 4427) and `--raster`. A vector page is
  admitted by ADR 4428's check 3, not page by page against a smaller raster.
- **Point 4 holds, read for XPS**: the package holds what the list holds, as paths, glyph runs,
  images and brushes, plus n-up and scaling as each sheet's outer `RenderTransform`, which is
  `viewer_host::printing::placed`. A fallback image is the oracle's pixels and no mark of its own.

