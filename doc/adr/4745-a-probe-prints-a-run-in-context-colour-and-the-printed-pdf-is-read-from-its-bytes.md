# 4745 — A probe prints a run in `ContextColor`, and the printed PDF is read from its bytes

Session 2566. Status: **accepted**. ADRs 4725 (its reopening), 4626, 4627; RFC 0017 sections 0 and 6;
ECMA-388 sections 12.1, 15.2 [M8.44].

## Context

ADR 4725 fills a glyph run with the oracle's sRGB under native colour, because Windows CI printed a
run filled `ContextColor ../Metadata/0.icc 1,0.1,0.5,0.2` white while a `<Path>` with the same fill
printed right, and ECMA-388 is met by that markup. It is reopened once a printed PDF says where the
colour was lost: in Windows' XPS print path, or in this tree's reading of the driver's PDF. Since
ADR 4725 no CI print carries such a run, so no artifact can answer.

## Decision

1. **The route is a library option no command line reaches.** `print_job::xps::Options` gains
   `context_colour_in_runs` (off by default) and `PrintJob` its setter; `quorra-print` has no option
   for it and the C ABI no setter. The probe is an example, `print-windows`' `glyph_run_probe`, which
   CI builds beside `printed_check`: it writes the job's package and spools the same job. A hidden
   switch in the executable was the other choice, and it was refused: a switch the release binary
   parses is a route to markup a consumer was seen to print white, shipped to every reader. The option
   in the library costs one documented field, and it is the shape ADR 4725's reopening names for its
   other outcome — a choice the job makes for a consumer shown to print the run.
2. **The probe reports and never fails.** Its CI step is `continue-on-error` and exits 0; it prints
   the job's report, `printed_colour`'s reading of the probe's printed PDF and of the default route's
   (`iccbased-colour.printed.pdf`), and `printed_check`'s figures. The package
   (`glyph-run-probe.xps`) and the printed PDF (`glyph-run-probe.printed.pdf`) are in `print-check`.
3. **The printed PDF is read by `pdf-syntax` alone**, through the new `printed_colour` example: the
   first page's content, and every form `Do` draws, walked operator by operator, counting each
   text-showing operator and each path fill by the fill space and colour (§8.6.8's Table 73
   operators; a `cs` resource resolved to its family, object and `/N`) and §9.3.6's rendering mode in
   force, with `q`/`Q` saving and restoring them. It reads no font and draws nothing, so its answer
   does not pass through the renderer whose reading is in question.

## The reading steps

```text
gh run download <run> -R close2/pdf-viewer -n print-check -D <dir>
cargo run -p print-windows --example printed_colour -- <dir>/glyph-run-probe.printed.pdf
cargo run -p print-windows --example printed_colour -- <dir>/iccbased-colour.printed.pdf
cargo run -p print-windows --example printed_check -- <dir>/iccbased-colour.pdf <dir>/glyph-run-probe.printed.pdf
```

Read the probe's `text` lines (the `fill` lines are the rectangle and the stroke's outline):

- **An `ICCBased` space with the line's components** (`0.1 0.5 0.2`), rendering mode 0, while
  `printed_check` reads the line white: the driver kept the colour and this tree misreads it — the
  defect is the renderer's, ADR 4725 point 1 is withdrawn.
- **A device space** (`DeviceRGB` `1 1 1`, or another white): the XPS print path lost the colour;
  ADR 4725 point 1 stands as a consumer's limit, and the figures name the colour it chose.
- **The right colour in a device space**: the consumer prints a run's `ContextColor`, and
  `context_colour_in_runs` becomes a choice for this consumer.
- **No `text` line, or a rendering mode that does not fill** (3 or 7, Table 104): the text is not
  painted as text; the `fill` lines then say whether the glyphs became paths, and in what colour.

## The answer

Windows CI run 47682067813 (`Microsoft Print to PDF`, an XPS driver) read the fourth way. The probe's
printed page has one text operator, in `DeviceGray` `0` under rendering mode 3, and no fill for the
line's glyphs; the same line written by ADR 4725's route prints in `DeviceRGB`
`0.101961 0.498039 0.2` under mode 0. The XPS print path kept the run's text and dropped its paint,
so this tree's reading of the driver's PDF is not the defect, and ADR 4725 point 1 stands as that
consumer's limit.

## Consequences

Every literal `Options` (two examples and four tests, `viewer-core`'s among them) states the field. The
probe adds one print and two readings to the Windows job, seconds against its build.
