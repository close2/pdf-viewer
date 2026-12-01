# 4188 — A soft mask's group is the blending space of what it paints, and the grey loss counts only greys it moves

Session 2438, an archive round. Status: **implemented** (`pdf-archive`: `survey/xobjects.rs`'s `form`;
`pdf-transform`: `archive/default_gray.rs`'s `composited_in_four`, `every_grey_in_four`, `moves_grey`).
Narrows ADR 4146's condition; context ADRs 2708, 2712, 4066. Clauses: ISO 32000-2 §11.5.3, §11.6.5.1
(Table 142), §11.6.6; ISO 19005-2 and ISO 19005-4 section 6.2.4.3.

## Context

ADR 4146 made the withheld `/DefaultGray` the loss `grey-as-the-press-black` wherever a grey might
composite in four components, because the survey recorded an isolated group's `CS` as the blending space
of what it paints and nothing for a soft mask's group: a grey inside a `DeviceCMYK` mask group could not
be told from one on the page, so the loss was stated where every grey sat in such a group and nothing moved.

## Decision

- **The survey records a soft mask's group as the blending space of its content, isolated or not.** A mask
  group is painted into no backdrop of the page's: §11.5.3 composites it with the backdrop Table 142's `BC`
  states in the components of its `CS`, and allows any kind of group, isolated or not. So `form`, reached
  by the `SMask` route, takes the group's `CS` as the blending space where it states one.
- **`composited_in_four` asks the colours alone.** Its second clause, any CMYK group in the file, stood in
  for the mask record that was missing; with it recorded, a CMYK group whose content paints no grey no
  longer withholds the default, so a grey on that page takes the `/DefaultGray`, a statement and no loss.
- **Where the default is withheld, the loss is stated only if a grey moves**: a grey colour with no
  explicit default painted outside a four-component blending space, a group blending in `DeviceGray`, or
  content the survey did not walk to its end. Otherwise the reason is `EVERY_GREY_IN_FOUR` and the grey
  rows are the intent's statement, as where nothing is grey.

## Consequences

`drawn_through_the_intent.rs`: grey only in the CMYK mask converts by default with no loss; grey in the mask
and on the page is the loss; grey on the page beside a mask painting ink alone takes the default. Every rule
reading the survey's blending record (the overprint and device-space rows) now sees a mask group's space as
the space its content blends in. veraPDF 1.30.3 passes the three outputs at `--flavour 2b` and `4`.
