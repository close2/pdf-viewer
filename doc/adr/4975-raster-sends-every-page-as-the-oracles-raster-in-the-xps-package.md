# 4975 — `--raster` sends every page as the oracle's raster, one image a page, in the XPS package

Session 2596. Status: **accepted**. RFC 0017 sections 3.8 and 4.2; ADRs 4427, 4545, 4710, 4869.

## Context

RFC 0017 section 4.2 lists `--raster`: "every page as the oracle's raster, section 3.8; the reader's
explicit request", and section 3.8's row: "XPS package of PNG bands at the printer's resolution,
clamped to RFC 0004's 150–600 dpi". The owner's `A1762` wants XPS's own constructs, a raster being
"only a fallback, or if the user explicitly asked for rasterizing". The writer already draws a whole
page as one PNG region where a page-level construct forces it (ADR 4427), at the resolution ADR 4545
chooses (`--dpi`, else the printer's, held to 150–600).

## Decision

1. **`--raster` is that whole-page region for every page**, with `Construct::Asked` as its reason, so
   the report's fallback line names it ("the whole page as a raster, as the reader asked") and the
   JSON report's `construct` is `asked`. Each page is placed in its cell under `--n-up` and
   `--scale` as any page is; the job's ticket is unchanged. `print_job::xps::Options::raster` is off
   by default and set only by `PrintJob::set_raster`.
2. **One image a page, not bands.** Section 3.8's bands are a way to bound memory while drawing; the
   package's bytes and what the printer is sent are one PNG of the page either way, and the writer's
   existing page-size refusal and `--max-spool` bound the cost. Splitting a page into bands is left
   to a round that measures a page the whole-page raster cannot hold.
3. **`--raster --no-fallback` is a usage error** (status 2, `RASTER_REFUSES_NOTHING`): the second
   refuses every region the first makes, so together they could print nothing. The executable
   refuses it while reading the command line, and the library when the job is prepared.
4. **Check 3's text half is not read** under `--raster`, and the report says so: it compares the
   package's glyph runs with the fields' printed text, and a raster page holds no glyph run — its
   text is the oracle's own drawing. Check 1 on the display list runs as before.
5. **`--dry-run`** writes the same package, and the plan's lines add `raster: every page as the
   oracle's raster at that resolution`.

## Consequences

`--raster` leaves `LATER`; `--route`, `--uri` and `--pdl` stay status 9, since each names a transport
(GDI, IPP, raw) not built. The C ABI gains no setter here, as `--no-fallback` has none either; both
are left to the round that takes the transports into the ABI. The Windows CI step that used
`--raster` to show status 9 must name `--route=gdi` instead. Tests: `placement.rs`' raster test (two
pages two image brushes on one sheet and no glyph run, both lines named, the contradiction refused)
and `options.rs`' parse test.
