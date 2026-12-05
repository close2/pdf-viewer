# 2549 — A print keeps an `ICCBased` colour under its own profile

2026-12-05, worktree `pdf-viewer-lane6` on main at `c945b24d8`. Record 2548's left; A1835.

- **ADR 4619 built (ADRs 4625 to 4627).** A print interpretation pushes a `pdf_render::ColourMark`
  for each solid fill, stroke and glyph fill or stroke whose source is `ICCBased` and that ADR
  4618 point 2 leaves untouched (opaque, `Normal`, no soft mask, no transfer, no overprint, the
  oracle's default intent and compensation, the device's components, a unit range), and counts
  the rest by reason (`ColoursInSrgb`). The profile's bytes ride on `icc::Profile::with_source`,
  shared with the decoded stream. The marks cross the confined protocol (each profile once a
  page), `PrintPage::colours`, and `print_job::xps` writes `ContextColor` under one profile part a
  distinct profile, `/Documents/1/Metadata/<n>.icc`, typed and related to its pages [M2.10].
- **Version 2 only** (ADR 4625): [M8.58] restricts a producer to ICC.1:2001-04 when it cannot
  ascertain the consumer; ADR 4618 point 3's "2.x or 4.0" is retired by it. Named colour, abstract
  and link classes, `Lab ` data, a component-count mismatch and a grey profile with neither `A2B1`
  nor `kTRC` each stay sRGB, by name.
- **Check 3** (ADR 4626): the reader converts a `ContextColor` with the oracle's own
  `Conversion::new(Compositing::Device, Rendering::compensating())`, so the read-back is the oracle's
  colour exactly and `LEVEL_BOUND` stands. `printed_check` reads each marked fill's centre against
  the original under an evidence bound of eight levels.
- **The writer** (ADR 4627): identity plus the painted colour, nothing inside a group below opacity
  one or an opacity mask, glyph runs split on the `Fill` text, `NotWritten` for a region's marks.
- **Opt-in**: `--native-colour`, `PrintJob::set_native_colour`, `quorra_print_job_set_native_colour`
  (header, C#); the job's report says so with both sets of reasons. Off, nothing changes.
- **Fixture**: `iccbased-colour.pdf` in `print_fixtures`; `ci.yml`'s Windows loop prints it with
  `--native-colour` and `printed_check` reads its colour. Not run on Windows (no push).
- **ADR 4621** (DeviceCMYK under the output intent) is not built; it is next.
- **Ledger**: no row moves (§8.6.5.5 stays `implemented`; ECMA-388 is not ledgered).

**Gates.** fmt, clippy `-D warnings --all-targets` over the eight crates, the Windows lint and
`print-windows`' msvc clippy, the worker bins, rustdoc, fuzz's check and conformance exit 0; nextest
of the set 5 169 of 5 171 first, the two `viewer-ffi` count tests updated for the new entry point,
then 0. `state.sh launch` 0, 49 banded, 0 outside. The turn walk exited 101 at a load of 28 on
`issue12841` and `22060`; an A/B against main in one clock hold, alternated three times, read B/A
0.98 and 1.02 on those rows and every row inside its band, so the misses were the load.

**Left**, in order: ADR 4621's output-intent route; the Windows run of the ICCBased fixture; a
`DefaultCMYK`-redefined DeviceCMYK fixture (ADR 4619's consequence) for the Windows check.
