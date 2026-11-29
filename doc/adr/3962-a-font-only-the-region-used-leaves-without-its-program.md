# 3962 — A font only the region used is written without its program and its ToUnicode

Session 2348. Status: **accepted**. Context: ADRs 3945, 1196; review 2324 finding D11;
ISO 32000-2 §12.5.6.23, §9.6.2, §9.8, §9.9, §9.10.3, Tables 109, 119 and 121.

## The decision

The walk records, for each font object a `Tf` names through a reference, whether it drew a code
outside every region or a code the removal took. A font of the second kind that is not of the
first is *only the region's* on that page. Its glyph descriptions are written out of the file
where nothing else can draw them. That holds where the font is not Type 3, is held by the page's
own `/Resources` `/Font`, and is referred to once in the whole document through holders that are
each referred to once. The font object then takes a slot of its own, and every reference reaches
a copy that has no `/ToUnicode` and no simple font's `/Encoding`. Its `/FontDescriptor`, and each
descendant's, is a new object without `/FontFile`, `/FontFile2`, `/FontFile3`, `/CharSet` and
`/CIDSet`. The report names the fonts in a departure.

## Why

A subset font's program holds the region's glyphs, so it is the removed text's shapes and often
little else. Its `/ToUnicode` maps their codes back to the text, `/CharSet` and `/Differences`
list the glyph names, and `/CIDSet` lists the CIDs. Each restates what §12.5.6.23 says shall be
removed. The dictionary itself stays: the `Tf` the edited content keeps still names it, and the
`TJ` adjustments that restore the removed advance are read at the size that `Tf` sets (§9.4.3),
so dropping the operator would move the text after it. Table 109's required entries are carried.

A font with any other referrer is kept whole. Another page, a form's own resources, an appearance
stream or the form's `/DR` may draw its glyphs, and one font object cannot be both. A Type 3 font
is kept as well, because its glyphs are the content streams that make it a font.

## What is left

A font that the region and the kept text both use keeps every glyph, including the region's.
Removing those glyphs would mean subsetting its program again, which no writer here does. The
whole-file scan reads each `/ToUnicode`'s mappings and each `/Differences` list as words
(`tests/redact.rs` `font_readings`), and reads a decoded program's bytes. It does not read a
Type 1 program's eexec-encrypted `/CharStrings` names.
