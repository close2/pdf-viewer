# 4293 — The host's fonts for XFA's layout are `/DR`'s, found by Table 120

Session 2463. Status: **accepted**. Context: `doc/questions/A1607` (text measured and fonts supplied by
the host), ADR 4278 (`xfa_form::layout::TextMetrics`), ADR 3097 and `doc/questions/A837` (the substitute
for an unreadable program), `doc/todo/78` section 4b slice 1. It reads XFA 3.3 pages 21, 58, 656, 734,
741–743 and 780–781 and ISO 32000-2 Table 120 and §9.2.4, and moves no ledger row.

## What is built

`pdf_model::xfa::form_fonts::FormFonts` implements `xfa_form::layout::TextMetrics`. It reads
`/AcroForm /DR /Font` once and, for each template `Font` the layout asks about, finds the face, loads it
the way the static half loads a `/DA` font (`pdf_font::LoadedFont::load`, and its substitute where the
program will not read), and keeps it, so that the conversion draws with the face the layout measured
with. A run's advance is the sum of §9.2.4's widths at the font's size, a line's reach Table 120's
`/Ascent` and `/Descent` as `pdf_font` reads them for a selection. `xfa-form` gains no font program and
no system lookup.

## The choices, each a choice

- **Where the fonts are.** XFA 3.3 page 21: "All fonts and images needed for the rendering are placed in
  the AcroForm document resources dictionary /AcroForm/DR". So `/DR` is the only document source.
- **Which entry is which typeface.** XFA names a typeface; neither XFA 3.3 nor ISO 32000-2 says which
  key or entry links the two. Table 120 states the font's side — `/FontFamily`, "the preferred font
  family name", and `/FontWeight`, of which "400 shall indicate a normal weight; 700 shall indicate
  bold" — so a typeface is the `/DR` font whose family it is, spaces and case aside (page 741 gives a
  typeface no case rule), bold at a weight of 600 or more (nearer 700 than 400), italic where Table
  123's `Italic` flag is set or `/ItalicAngle` is negative. Where the descriptor states no family, the
  `/BaseFont` is read as a PostScript name: subset tag off, family before the first `-` or `,`, style
  after it. The sampled shell PDFs' fonts state `/FontFamily (Arial)` with `/FontWeight 700` under the
  key `Arial-BoldMT`; the key is a name and is never read as one.
- **A typeface `/DR` does not hold.** Page 58: "When the XFA processor is unable to supply the requested
  font it substitutes whatever font is available that it considers the best match." The stand-in is the
  face this program draws an unembedded font of that name from (`LoadedFont::standard`: one of
  §9.6.2.2's fourteen for Courier, Helvetica and Times, else `pdf_font`'s substitute for `Name,Style`),
  and it is **said by name**: `Generated::unsupplied` lists each typeface a drawn run was set in that
  `/DR` did not supply, and what stood in. A weight or posture `/DR` lacks is not taken from the family's
  other faces. Courier, the default typeface (page 743), is asked for by every container's line and
  named only where text was drawn in it.
- **A character with no code** is measured as nothing, drawn as nothing and recorded once
  (`FormFonts::unset`), the static half's refusal to encode a value turned into a statement because the
  layout must go on.
- **No kerning.** Page 743's `kerningMode` defaults to `none`; the attribute is not yet read.

## What the template now reads for it

- **The text's colour** (`Font::colour`). Page 734: "In the absence of a fill element the object is
  drawn without any fill, except for text which is drawn with a solid black fill", and a `fill` with no
  `color` "defaults to white"; page 656's `value` is `r,g,b` in sRGB. A `value` that does not read is
  noted and the text stays black. The fill's type is the drawing slice's.
- **The page's size** (`Medium`, ADR 4294). Pages 780–781: the `pageArea`'s `medium` has a `short` and a
  `long` edge, and `landscape` puts the long one at the top. A medium stating neither edge names its
  `stock` only as "the key used to find the appropriate section in the XDC file", which no resource
  carries, so the page keeps no size and the layout declines it by name.
