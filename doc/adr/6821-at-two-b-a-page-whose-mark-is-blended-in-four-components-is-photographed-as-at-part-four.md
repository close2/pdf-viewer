# 6821 — At 2b a page whose mark is blended in four components is photographed, as at part 4

Session 2827. Status: **accepted**. Context: ADR 3358 (the part 4 route, whose part 2 exclusion
this withdraws), ADRs 2394, 2516, 4065, 6798; `doc/questions/A681`, `A694` item 1; the amendment
for a page photographed as this reader draws it, in `doc/scope-ratifications.md`. Clauses: ISO
32000-2 §8.6.5.6, §8.6.7, §11.7.4.3; ISO 19005-2 sections 6.2.4.2 and 6.2.4.3. Code:
`crates/pdf-archive-convert/src/prepare.rs` (`photographs_blended`), `fenced.rs` (`BLENDED`,
`Fenced::blended`), `overprint.rs` (`default_history`). Tests: `tests/archive/overprint_beside_a_default.rs`.

## Context

Round 2824 refused part 2's `DeviceN` default inside a group blending in four components (ADR
6798), and two census sources stopped there at 2b under `as-if-printed`: `363_Risk…` and
`response-to-fiber-concerns[1]`, the two ADR 3358 photographs at part 4.

## The reading

§11.7.4.3 composites a `DeviceCMYK` mark by the mode in such a group and a `DeviceN` mark with every
component it names, so the `DeviceN` default moves the window. The `ICCBased` default makes the mark
one ISO 19005-2 section 6.2.4.2 forbids mode 1 for, exactly as at part 4. Neither default can leave
the page as the window draws it. The photograph can, and the reason ADR 3358 gave for keeping part 2
out ("whose `DeviceN` default leaves the marks `DeviceCMYK`") went when ADR 4065 gave part 2 the same
`ICCBased` stand-in that part 4 has.

**The boundary.** The amendment's own text names the case of a page whose text no reader could read.
A694 item 1 widened the photograph, under `as-if-printed` at 2b and every part 4 flavour (2u and 2a
excluded), to pages a fault keeps (ADR 2516), and ADR 3358 took the blended page under that answer
and A681. A694 does not tell 2b apart from part 4. The provenance test also holds: every mark is the
producer's as this reader draws it, and nothing is composed.

## Decision

- **The blended pages are photographed at 2b as at part 4**, where the profile grants `page-as-image`
  and the `ICCBased` default is prepared. The default answers every other page, and the row's
  decision carries the photographs' losses (`cmyk_answer_under_part_four`, unchanged).
- The page is photographed under its own part's `DeviceCMYK` row: `BLENDED` holds both rows' names.
- The history entry for states written 0 beside the default cites the section 6.2.4.2 of the part
  that was written. It cited ISO 19005-4 at 2b as well.
- `as-shown`, 2u and 2a keep the refusal (A694 item 1).

## Consequences

Both sources are now written at 2b under `as-if-printed`. Page 1 of each is photographed at 300 dpi
under part 2's row, and the row loses `press-assumed`, `page-as-image` and `text-as-image`.
`response-to-fiber-concerns[1]` also loses `overprint-mode` and `tagging-of-photographed-pages`, and
its history cites ISO 19005-2. veraPDF 1.30.3 passes both at 2b, and both still pass at part 4. This
is reopened if A694 item 1 is narrowed, or if this reader composites the special blend mode
some other way.
