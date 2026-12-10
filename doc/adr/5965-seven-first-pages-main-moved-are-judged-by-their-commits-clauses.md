# 5965 — Seven first pages main moved are judged by their commits' clauses, and held again

Status: **accepted**. ISO 32000-2 §10.7.4, §8.4.3.2, §12.7.3 (Table 224), §12.7.4.3; `CLAUDE.md`
principle 5; ADRs 1016 (the raster golden), 4342, 4343, 5565.

## Context

`raster_golden` failed on main and on round 2716's branch alike on seven first pages, the digests
equal on both trees. The golden lines were last set at `0572826d4`. A probe printing each layer of
the seven (the display list's digest, the reports' text, the raster's digest and a PNG) was run at
the golden's commit, at main, and at the commits between them the bisection chose. Two commits
moved all seven, and nothing else did.

## The moves

- **`45e2e1d3e` (round 2506, ADRs 4342 and 4343)** moved six. Five are the reports alone:
  `checkbox-bad-appearance`, `checkbox_no_appearance`, `issue15557`, `issue7446` and
  `poppler-395-0-fuzzed` each report one `Unsupported::Annotation` that now carries the annotation's
  object, ADR 4343's construction so that a sentence can name the widget; the text of every
  detail, the display list and every pixel are unchanged. The sixth, `PDFBOX-3148-2-fuzzed`, moved
  all three layers: its one widget (object 10, a multiline `/Tx` field, `/V (1\n2\n3\n4)`, no
  `NeedAppearances`) has a stored appearance stream cut short to four bytes that shows no text, and
  ADR 4342 lays the value out from `/V` where Table 224's `NeedAppearances` was owed and not given,
  and says so (`AppearanceRepaired`). The field's `/Verdana` program is a `/FontFile2` whose
  ASCII85 data does not decode (qpdf reports the same of object 18), so the value is set in the
  substitute face its font dictionary describes, also said. 161 pixels: the four lines "1" to "4"
  appear where the page drew nothing.
- **`f9cb40cf0` (round 2670, ADR 5565)** moved `bug1743245`'s raster under an unchanged list. A
  vertical stroke of width 0.158 pixels at x = 0.158 runs down the page's left edge; §8.4.3.2's
  thinnest line is the library's anti-aliased hairline (ADR 3333), which writes a pair of pixels
  across the line, columns −1 and 0. The library's blitter clamped the pair into the surface, so
  column 0 took the off-page pixel's coverage as well (level 57). Drawn clear of the edge, column 0
  holds its own coverage alone (level 87, a darkening of 167 of 254, the pair's on-page share),
  and the off-page pixel is off the page, as §10.7.4's half-open pixel squares place it: 588
  pixels of column 0 by 30 levels. Two horizontal hairlines crossing the whole page, drawn through
  the same scratch surface, move 29 pixels where they cross the verticals by one level.

## Decision

Each move is what its commit's decision says it should be, and the decision stands on the clause
it cites; none is a defect. The seven lines of `crates/pdf-model/tests/raster_golden.tsv` are
regenerated with this record as their reason. The before and after pictures of the two pages whose
pixels moved are `pdfbox-before-after.png` and `bug1743245-corner.png` under the round's scratch.

## Consequences

- The golden holds again on main's pixels; the next walk that moves a line is a change of its own.
- Every commit between the golden's last setting and `45e2e1d3e` let it fail for a week, because
  the walk is not a merge gate (ADR 1016); this record does not change that.
