# 2572 — The XPS writer against ECMA-388

2026-12-06, `pdf-viewer-lane5` on main at `4e21ed214`. `print-job`'s XPS writer (`crates/print-job/src/xps/`)
was built clause by clause in rounds 2531 to 2566 and never read whole against ECMA-388 (first edition,
June 2009; a copy outside the tree, cited here by section). This review reads every `[M…]` and `[S…]`
requirement the standard addresses to a producer, or to the package and its markup, against the
writer.

## How it was read

The requirement list was transcribed by script from the standard's text: 422 distinct tags, 273 `M` and
149 `S` (`O` tags permit and bind nothing). 252 bind a producer or the package (the table below), 157
bind a consumer alone and 13 bind neither (signature policy, an example). Every producer row was judged
here against the code; the consumer rows were read for the places where clause 18 draws a figure
otherwise than ISO 32000-2 §8.5.3 paints it, since a producer "MUST generate `OpenXPS` Documents that
can be accurately rendered by following the rules described in this clause" [M11.1] — and that is
where the findings that change paper are. Check 3 (ADR 4428) renders the read-back with the oracle,
which follows ISO 32000-2, so it cannot see a figure clause 18 draws differently: findings 1 to 3 all
passed it.

**Counts**: 102 met, 12 broken — [M11.1] and [S10.2] fixed here, [S4.1] fixed for strokes, [S2.20] and [S2.27] deliberate, and [M0.5], [M1.1] and [S1.1] the sums of the rest — and 138 not reached — the writer
writes no structure, signature, thumbnail, DiscardControl, TIFF, JPEG XR, scRGB, named colour, 3D,
BleedBox, ContentBox, remote dictionary or `Glyphs` style simulation.

## Findings fixed, in the order a person sees them on paper

1. **A fill of no area printed nothing** (section 18.1.4, [M11.1]; ADR 4781). "By definition, a shape
   with an area width of 0 (that is, no included area) does not touch or cover any pixel centers";
   §10.7.4 paints the pixels under it, and documents rule tables with `x y w 0 re f`. Now written as the
   subpaths with area plus `pdf_render::split_collapsed_fill`'s pixel marks. Test:
   `rendering_rules.rs` `a_fill_of_no_area_is_written_as_the_pixels_the_oracle_paints` (failed first:
   the read-back held the collapsed figure).
2. **A stroked subpath of no length printed a dot or a square §8.5.3.2 does not paint** (section
   18.6.8, [M11.1]; ADR 4782). Now `pdf_render::split_degenerate`'s split: the subpaths with length
   stroked, the round cap's circles filled, nothing else. Tests: `rendering_rules.rs`
   `a_stroked_subpath_of_no_length_is_a_dot_under_a_round_cap_and_nothing_otherwise` (failed first:
   the `m h` and `m l` subpaths were figures), `figures.rs`' unit test.
3. **A zero-length stroked segment cut a mitre to a limit of 1** (section 18.6.7.3, [S4.1]; ADR
   4783) — the rectangle `m l l l l h`'s closing `Z` is one. Stroked figures now state no segment of
   no length and leave the line back to the start to the `Z`. Tests: `rendering_rules.rs`
   `a_stroked_figure_states_no_segment_of_no_length` (failed first), `figures.rs`' unit test.
4. **A run past Table 18–1's 5 000 glyphs** ([S11.8], a row the transcription files under consumers, [M11.5]: a consumer past its limit loses the
   page; ADR 4784). Runs end at 5 000. Test: `runs.rs`
   `a_run_ends_at_table_18_1s_five_thousand_glyphs` (failed first: 5 001).
5. **The job's ticket followed the sequence it is attached to** (section 17.1, [S10.2]; ADR 4785): a
   streaming consumer met the copies, duplex and paper after the sequence. Test: `rendering_rules.rs`
   `the_jobs_ticket_is_written_before_the_sequence_it_is_attached_to` (failed first).

Beside the standard: check 3's reader took a part's bytes by its directory record alone and did
not see a damaged local header; finding 5's order put `read_back.rs`' damaged byte in one, and the
reader now refuses a local header that is not its directory record's (ADR 4786).

## Findings left, in order

6. **Dash arrays past Table 18–1** ([S11.8]): more than 1 000 dash-gap segments, or a dash divided by
   a thin width past ±10¹², is written as it stands; a consumer may refuse the page ([M11.5]). The
   construction: a `Construct` for either, as `PastTheLimits` is for the width.
7. **No empty `PrintTicket`** on the `FixedDocument` and on a page without a device profile ([S10.4],
   one shared [S10.6]).
8. **No `ContentBox`** on `FixedPage` ([S3.1]); the list's content clip would state it.
9. **No core properties part** ([S10.17]).
10. **Zero-length segments in fills and clips** ([S4.1]); they change no filled area under clause 18.
11. Deliberate, named: fonts end `.odttf` although they are CFF ([S2.20] names TrueType's;
    ADR 4551), and images and fonts are under `/Resources/` rather than `/Documents/1/Resources/`
    ([S2.27]); a one-document job shares nothing between documents either way.

**Observations that are not producer requirements**: clause 18 leaves a line thinner than a pixel
implementation-defined (section 18.1.4, [O11.4], [O11.5]), so a vector line the oracle draws at a
fraction of a pixel may print lighter or heavier; a right-to-left line's `UnicodeString` is in the
order its glyphs are placed (`BidiLevel` 0), so its text reads reversed while its marks are right;
section 18.6 says nothing of a dash that ends at a figure's `Z`, which §8.4.3.6 decides
(`pdf_render::opened_where_a_dash_ends_at_the_close`).

**What a Windows run must show**: the three constructions of findings 1 to 3 are marks a consumer
of clause 18 now draws as the oracle does; `print-windows`' CI loop prints none of them yet — a
fixture with an `x y w 0 re f` rule, an `m h S` under each cap and a thick mitred `m l l l l h` printed
through "Microsoft Print to PDF" and read back would confirm it.

## The table

Every producer-addressed requirement. The sentence column is the transcription's, cut at 170
characters; the standard's text governs.

| tag | section | requirement | verdict | where, test, or why |
|---|---|---|---|---|
| M0.5 | 2.2 Implementation Conformance | Any OpenXPS Document instances it creates MUST conform to this Standard [M0.5]. | broken | findings 1-3 (M11.1) and the rows below |
| M0.6 | 2.2 Implementation Conformance | It MUST NOT introduce any non-conforming OpenXPS Document content when modifying an OpenXPS Document instance [M0.6]. | not reached | the writer modifies no package |
| M0.7 | 2.2 Implementation Conformance | When a producer chooses to use an “OPTIONAL” or “RECOMMENDED” feature in an OpenXPS Document instance, then the producer MUST create or modify that feature in a manner... | met | each optional feature used (resources, runs, tickets, profiles) is written to its clause, rows below |
| M1.1 | 8 OpenXPS Document Format | OpenXPS Documents MUST observe all conformance requirements [M1.1] | broken | as M0.5 |
| M1.2 | 2.1 Requirements Terminology | [Example: [M1.2] is a MUST requirement, [S2.4] is a SHOULD requirement, and [O3.9] is a MAY requirement. end example] | not reached | an example sentence, not a requirement |
| M2.1 | 9.1 Fixed Payload | All content to be rendered MUST be contained in the OpenXPS Document [M2.1]. | met | every mark is the page's markup or a part of the package; write.rs `write`; read_back.rs |
| M2.2 | 9.1 Fixed Payload | Each OpenXPS Document part MUST use only the appropriate content type specified in §D.2 [M2.2]. | met | content types from Table D-4 by extension and override; write.rs `content_types`, native.rs PROFILE_CONTENT_TYPE |
| M2.3 | 9.1 Fixed Payload | An OpenXPS Document MUST contain exactly one FixedDocumentSequence part per fixed payload. | met | one FixedDocumentSequence; write.rs `sequence_parts` |
| M2.4 | 9.1 Fixed Payload | An OpenXPS Document MUST contain at least one FixedDocument part per fixed payload. | met | one FixedDocument; write.rs `sequence_parts` |
| M2.5 | 9.1 Fixed Payload | An OpenXPS Document MUST contain at least one FixedPage part per fixed payload. | met | WriteError::NoPages refuses an empty job; write.rs `write` |
| M2.6 | 9.1 Fixed Payload | A <Glyphs> element in FixedPage markup MUST reference a Font part that exists in the OpenXPS Document. | met | a run's font is a part of `runs::collect`'s, written when used; write.rs `fonts_parts`; glyph_runs.rs |
| M2.7 | 9.1 Fixed Payload | An <ImageBrush> element in FixedPage markup MUST reference an Image part that exists in the OpenXPS Document. | met | ImageParts entries written beside each reference; write.rs `image_path`; read_back.rs image tests |
| M2.8 | 9.1 Fixed Payload | If FixedPage markup references a Remote Resource Dictionary part, it MUST be included in the OpenXPS Document | not reached | no remote resource dictionary is written |
| M2.10 | 9.1.1 Fixed Payload Relationships | Resources, which include fonts, images, color profiles, and remote resource dictionaries, that are referenced by inline URIs but are necessary to render the page MUST ... | met | fonts, images, profiles each a Required Resource from the page; write.rs `write`; native_colour.rs |
| M2.12 | 9.1.1 Fixed Payload Relationships | A Restricted Font relationship is REQUIRED for each print and preview font used, from the FixedDocument part to the preview and print Font part. | not reached | every rebuilt font states Editable embedding (font.rs fsType), no print-and-preview font |
| M2.14 | 9.1 Fixed Payload | The OpenXPS Document StartPart relationship MUST point to the FixedDocumentSequence part that identifies the root of the fixed payload [M2.14]. | met | StartPart names /FixedDocumentSequence.fdseq; write.rs `sequence_parts` |
| M2.15 | 9.1.2 FixedDocumentSequence Part | The order of <DocumentReference> elements determines document order and MUST be preserved [M2.15]. | met | one DocumentReference |
| M2.16 | 9.1.3 FixedDocument Part | The order of <PageContent> elements determines page order and MUST be preserved [M2.16]. | met | PageContent in the list's page order; write.rs `write` |
| M2.17 | 9.1.5.1 JPEG Image Parts | JPEG image parts MUST contain images that are compressed according to ITU-T T.81 [M2.17]. | met | a JPEG part is the document's own T.81 baseline/progressive codestream, decoded and compared; jpeg.rs; jpeg_passthrough.rs |
| M2.18 | 9.1.5.2 PNG Image Parts | PNG image parts MUST contain images that conform to the PNG specification [M2.18]. | met | PNG from the `png` encoder; image.rs |
| M2.25 | 9.1.5.3 TIFF Image Parts | TIFF image parts MUST contain images that conform to the TIFF specification [M2.25]. | not reached | no TIFF written |
| M2.35 | 9.1.5.4 JPEG XR Image Parts | JPEG XR image parts MUST conform to the JPEG XR specification [M2.35] | not reached | no JPEG XR written |
| M2.36 | 9.1.6 Thumbnail Parts | Each FixedPage part MUST NOT have more than one thumbnail part attached [M2.36]. | not reached | no thumbnail part is written |
| M2.37 | 9.1.6 Thumbnail Parts | These thumbnails MUST be in either JPEG or PNG format [M2.37]. | not reached | no thumbnail part is written |
| M2.38 | 9.1.7 Font Parts | The fragment contained in the FontURI attribute value MUST be an integer between 0 and n−1, inclusive, where n is the number of font faces contained in the TrueType Co... | met | no fragment written: every font part is one font |
| M2.39 | 9.1.7 Font Parts | OpenXPS Documents MUST support the OpenType font format (ISO/IEC 14496-22:2007), including TrueType and CFF fonts [M2.39]. | met | an OTTO CFF OpenType font of the nine required tables; font.rs; glyph_runs.rs |
| M2.40 | 9.1.7.2 Open Font Format Embedding | Therefore, producers MUST observe the guidelines and mechanisms described below in order to honor the licensing rights specified in Open Font Format fonts [M2.40]. | met | rebuilt fonts carry the rights they state (Editable); font.rs |
| M2.42 | 9.1.7.2 Open Font Format Embedding | For fonts with “Restricted license embedding” licensing intent, producers MUST NOT embed the font. | not reached | no restricted font: the rebuilt font is this writer's own outlines |
| M2.43 | 9.1.7.2 Open Font Format Embedding | However, FixedDocuments referencing any preview and print fonts MUST NOT be modified or edited [M2.43]. | not reached | no print-and-preview font |
| M2.44 | 9.1.7.2 Open Font Format Embedding | For fonts with “Print and preview embedding” licensing intent, producers MUST perform embedded font obfuscation. | not reached | no print-and-preview font |
| M2.46 | 9.1.7.2 Open Font Format Embedding | For fonts with “Editable embedding” licensing intent, producers MUST perform embedded font obfuscation. | met | Editable fonts obfuscated; font.rs `obfuscate`, runs.rs; glyph_runs.rs `a_fonts_key_does_not_reach_the_package` |
| M2.48 | 9.1.7.2 Open Font Format Embedding | For fonts with “No subsetting” licensing intent, producers MUST perform embedded font obfuscation. | not reached | fsType states no No-subsetting bit |
| M2.49 | 9.1.7.2 Open Font Format Embedding | For fonts with “No subsetting” licensing intent, producers MUST NOT subset the font. | not reached | as M2.48 |
| M2.51 | 9.1.7.2 Open Font Format Embedding | For fonts with “Bitmap embedding only” licensing intent, producers MUST perform embedded font obfuscation for bitmap characters only. If no bitmap characters are prese... | not reached | no bitmap-only font |
| M2.53 | 9.1.7.3 Embedded Font Obfuscation | If a producer is required to perform embedded font obfuscation, it MUST satisfy the following requirements [M2.53] | met | obfuscation per 9.1.7.3; font.rs `obfuscate`, `part_segment` |
| M2.54 | 9.1.7.3 Embedded Font Obfuscation | The last segment of the part name MUST be of the form “B03B02B01B00-B11B10-B21B20-B30B31-B32B33B34B35B36B37” or “B03B02B01B00-B11B10-B21B20-B30B31-B32B33B34B35B36B37.e... | met | GUID-form last segment; font.rs `part_segment` |
| M2.59 | 9.1.9 PrintTicket Parts | PrintTicket parts can be attached only to FixedDocumentSequence, FixedDocument, and FixedPage parts, and each of these parts MUST attach no more than one PrintTicket [... | met | one ticket each on the sequence and on a page that names a device profile; write.rs `page_ticket` |
| M2.70 | 9.3.2 XML Usage | If any such part includes an encoding declaration (as defined in §4.3.3 of the XML Standard), that declaration MUST NOT name any encoding other than UTF-8 or UTF-16 [M... | met | no XML declaration names an encoding other than UTF-8; markup is UTF-8 |
| M2.71 | 9.3.2 XML Usage | As mitigation for this potential threat, DTD content MUST NOT be used in the XML markup defined in this Standard, and consumers MUST instantiate an error condition whe... | met | no DTD |
| M2.72 | 9.3.2 XML Usage | In particular, the XML content MUST NOT contain elements or attributes drawn from namespaces that are not explicitly defined in the corresponding XSD unless the XSD al... | met | only the XPS, resource-key, package and Print Schema namespaces |
| M2.73 | 9.3.2 XML Usage | XML content MUST NOT contain elements or attributes drawn from “xml” or “xsi” namespaces unless they are explicitly defined in the W3C XSD schema or by other means in ... | met | no xml or xsi attribute in XPS markup but xml:lang on FixedPage (defined); xsi:type only in the Print Schema ticket, which is not markup of this Standard |
| M2.74 | 9.3.3.2 Properties | Properties MUST NOT be set more than once, regardless of the syntax used to specify the value [M2.74]. | met | each property set once, attribute or property element |
| M2.75 | 9.3.4 Whitespace | OpenXPS Document markup MUST NOT use the xml:space attribute [M2.75]. | met | no xml:space |
| M2.76 | 9.3.5.1 xml:lang Attribute | The language of the contents of an OpenXPS Document MUST be identified using the xml:lang attribute, the value of which is inherited by child and descendant elements [... | met | xml:lang on FixedPage; write.rs `open_page` |
| M2.80 | 9.1.2 FixedDocumentSequence Part | Each <DocumentReference> element MUST reference a FixedDocument part by relative URI [M2.80]. | met | relative reference; names.rs `reference` and its test |
| M2.81 | 9.1.3 FixedDocument Part | Each <PageContent> element MUST reference a FixedPage part by relative URI [M2.81]. | met | relative reference; names.rs |
| M2.82 | 9.1.4 FixedPage Part | The <ImageBrush> and <Glyphs> elements or their child or descendant elements can reference Image parts or Font parts by URI. They MUST reference these parts by relativ... | met | ImageBrush and Glyphs references relative; names.rs |
| M2.86 | 9.1.10 SignatureDefinitions Part | Signature definitions MUST conform to the Signature Definitions schema as defined in §A.1 [M2.86]. | not reached | no signature definitions |
| M2.87 | 9.3.3.2.3 Property Element Syntax | The order of child property elements is significant: they MUST occur before any contents of the parent element and they MUST appear in the sequence specified in the sc... | met | property elements (Canvas.Clip, Canvas.OpacityMask, Path.Fill, Glyphs.Fill, FixedPage.Resources) first; write.rs |
| M2.88 | 9.3.5.1 xml:lang Attribute | xml:lang is REQUIRED for <FixedPage> elements [M2.88]. | met | xml:lang="und" on FixedPage; write.rs `open_page` |
| M2.89 | 9.3.5.1 xml:lang Attribute | xml:lang MUST NOT be used on any other fixed page markup element [M2.89]. | met | no xml:lang elsewhere |
| M2.90 | 9.3.5.1 xml:lang Attribute | xml:lang is also REQUIRED for the <DocumentOutline> element for document structure [M2.90]. | not reached | no DocumentOutline |
| M2.91 | 9.1.5.4 JPEG XR Image Parts | JPEG XR image parts MUST conform to the JPEG XR specification [M2.35] and MUST use the Tag-based file format defined in Annex A of the JPEG XR specification [M2.91]. | not reached | no JPEG XR |
| M2.92 | 9.1.7.2 Open Font Format Embedding | Regarding restricted license embedding, if only this bit is set, the font MUST NOT be modified, embedded or exchanged in any manner without obtaining permission from t... | not reached | no restricted font |
| M2.93 | 9.1.7.4 Print and Preview Restricted Fon | When editing content, producers MUST instantiate an error condition when encountering any font with the print and preview restriction bit set for which no Restricted F... | not reached | the writer edits no content |
| M3.1 | 10.1 <FixedDocumentSequence> Element | The order of <DocumentReference> elements MUST match the order of the documents in the fixed document sequence [M3.1]. | met | one document |
| M3.2 | 10.1.1 <DocumentReference> Element | The specified URI MUST refer to a FixedDocument part within the OpenXPS Document [M3.2]. | met | refers to /Documents/1/FixedDocument.fdoc |
| M3.3 | 10.1.1 <DocumentReference> Element | Producers MUST NOT produce a document with multiple <DocumentReference> elements that reference the same fixed document [M3.3]. | met | one DocumentReference |
| M3.4 | 10.2 <FixedDocument> Element | The order of <PageContent> elements MUST match the order of the pages in the document [M3.4]. | met | page order kept |
| M3.5 | 10.2.1 <PageContent> Element | The content identified MUST be a FixedPage part within the OpenXPS Document [M3.5]. | met | each PageContent names its page part |
| M3.6 | 10.2.1 <PageContent> Element | Producers MUST NOT produce markup where a <PageContent> element references the same fixed page referenced by any other <PageContent> element in the entire OpenXPS Docu... | met | each page once |
| M3.7 | 10.3.1 BleedBox Attribute | The BleedBox BleedOriginX value MUST be less than or equal to 0 [M3.7]. | not reached | no BleedBox |
| M3.8 | 10.3.1 BleedBox Attribute | The BleedBox BleedOriginY value MUST be less than or equal to 0 [M3.8]. | not reached | no BleedBox |
| M3.9 | 10.3.1 BleedBox Attribute | The BleedBox BleedWidth value MUST be greater than or equal to the fixed page Width attribute value plus the absolute value of the Bleedbox BleedOriginX value [M3.9]. | not reached | no BleedBox |
| M3.10 | 10.3.1 BleedBox Attribute | The BleedBox BleedHeight value MUST be greater than or equal to the fixed page Height attribute value plus the absolute value of the BleedBox BleedOriginY value [M3.10]. | not reached | no BleedBox |
| M3.11 | 10.3.2 ContentBox Attribute | The ContentBox ContentOriginX value MUST be greater than or equal to 0 and less than the fixed page Width attribute value [M3.11]. | not reached | no ContentBox (S3.1, left 8) |
| M3.12 | 10.3.2 ContentBox Attribute | The ContentBox ContentOriginY value MUST be greater than or equal to 0 and less than the fixed page Height attribute value [M3.12]. | not reached | no ContentBox |
| M3.13 | 10.3.2 ContentBox Attribute | The ContentBox ContentWidth value MUST be less than or equal to the difference between the fixed page Width attribute value and the ContentBox ContentOriginX value [M3... | not reached | no ContentBox |
| M3.14 | 10.3.2 ContentBox Attribute | The ContentBox ContentHeight value MUST be less than or equal to the difference between the fixed page Height attribute value and the ContentBox ContentOriginY value [... | not reached | no ContentBox |
| M3.20 | 10.4 <Canvas> Element | The x:Key attribute of the <Canvas> element MUST be present when the element is defined in a resource dictionary. It MUST NOT be specified outside a resource dictionary. | not reached | no Canvas resource |
| M3.21 | 10.2.1 <PageContent> Element | The <PageContent> element has one allowable child element, <PageContent.LinkTargets>, and it MUST NOT contain more than a single child element [M3.21]. | met | no LinkTargets written |
| M3.22 | 10.3 <FixedPage> Element | The fixed page MUST specify a height, width, and default language [M3.22]. | met | Width, Height and xml:lang on every FixedPage; write.rs `open_page` |
| M4.1 | 11.1 <Path> Element | The x:Key attribute of the <Path> element MUST be present when the element is defined in a resource dictionary. It MUST NOT be specified outside a resource dictionary. | not reached | no Path resource |
| M4.2 | 11.2.1.1 <PathGeometry> Element | The x:Key attribute of the <PathGeometry> element MUST be present when the element is defined in a resource dictionary. It MUST NOT be specified outside a resource dic... | met | each PathGeometry resource has x:Key P<n>; write.rs `write_resources`; read_back.rs `a_repeated_outline_is_one_shared_geometry` |
| M4.3 | 11.2.1.1 <PathGeometry> Element | Producers MUST NOT specify the path figures of a geometry with both the Figures attribute and a child <PathFigure> element [M4.3]. | met | Figures attribute only, no PathFigure children |
| M4.4 | 11.2.1.3 Figures Attribute | The <PathGeometry> element’s Figures attribute can be used to describe the path figures the geometry contains using abbreviated syntax (see §11.2.3) with the exception... | met | abbreviated syntax per 11.2.3; markup.rs `path_data` |
| M4.5 | 11.2.2.2.1 Out-of-Range Attributes | The x or y radius in the Size attribute MUST NOT be negative [M4.5]. | not reached | no ArcSegment |
| M4.6 | 11.2.3 Abbreviated Geometry Syntax | This command MUST appear only as the first command in the abbreviated geometry syntax [M4.6]. | met | F0/F1 only first, only in a Path's Data; markup.rs `path_data` |
| M4.7 | 11.2.3 Abbreviated Geometry Syntax | This command MUST NOT be specified in the value of the Figures attribute of the <PathGeometry> element [M4.7]. | met | Figures written with no fill-rule command (`path_data(_, None)`); write.rs `open_clip`, `write_resources` |
| M4.8 | 11.2.3 Abbreviated Geometry Syntax | The first figure in a geometry MUST begin with a Move command [M4.8]. | met | list paths begin with a MoveTo (ISO 32000-2 §8.5.2.1); markup.rs `path_data` |
| M5.1 | 12.1 <Glyphs> Element | When this attribute is missing, the text in the UnicodeString attribute value MUST be interpreted as having a caret stop between every Unicode UTF-16 code unit and at ... | met | no CaretStops; the default applies |
| M5.3 | 12.1 <Glyphs> Element | The x:Key attribute of the <Glyphs> element MUST be present when the element is defined in a resource dictionary. It MUST NOT be specified outside a resource dictionary. | not reached | no Glyphs resource |
| M5.4 | 12.1.3 Indices Attribute | The sum of the code unit counts for all the GlyphMapping entries in the Indices attribute MUST NOT exceed the number of UTF-16 code units in the UnicodeString attribut... | met | cluster code-unit counts sum to the UnicodeString; runs.rs `markup`; glyph_runs.rs |
| M5.5 | 12.1.3 Indices Attribute | If there is not a one-to-one mapping between code units in the UnicodeString attribute and the glyph indices, the GlyphIndex value in the Indices attribute MUST be spe... | met | (k:1) and (k:n) clusters; runs.rs `markup`; glyph_runs.rs |
| M5.6 | 12.1.3 Indices Attribute | So that rounding errors do not accumulate, the advance MUST be calculated as the exact unrounded origin of the subsequent glyph minus the sum of the calculated (that i... | met | advances from exact unrounded origins; runs.rs `extend`, `markup` |
| M5.7 | 12.1.4 UnicodeString Attribute | In order to use an open brace at the beginning of the Unicode string, it MUST be escaped with a prefix of “{}” [M5.7]. | met | "{}" prefix; runs.rs `markup` |
| M5.12 | 12.1.5 StyleSimulations Attribute | Producers MUST lay out algorithmically emboldened glyphs using advance widths that are 2% of the em size larger than when not algorithmically emboldened [M5.12]. | not reached | no StyleSimulations |
| M5.14 | 12.1.5 StyleSimulations Attribute | Producers MUST lay out algorithmically italicized glyphs using exactly the same advance widths as when not algorithmically italicized [M5.14]. | not reached | no StyleSimulations |
| M5.15 | 12.1.6.2 IsSideways and BidiLevel Effect | Producers MUST NOT specify text that is both right-to-left (BidiLevel attribute set to an odd value) and vertical (IsSideways attribute set to true) [M5.15]. | met | BidiLevel 0 and IsSideways false always |
| M5.20 | 12.1.7 DeviceFontName Attribute | If a device font name is specified, each of the <Glyphs> element’s Indices glyphs MUST include a specified advance width and MUST include specified x and y offset valu... | not reached | no DeviceFontName |
| M5.22 | 12.1.9 CaretStops Attribute | If there are insufficient flags in the CaretStops string to correspond to all the UTF-16 code units in the Unicode string, all remaining UTF-16 code units in the Unico... | not reached | no CaretStops |
| M5.23 | 12.1.3 Indices Attribute | If the Indices attribute is specified, the values provided MUST be used in preference to values determined from the UnicodeString attribute alone [M5.23]. | met | Indices always written with each advance |
| M5.25 | 12.1.3 Indices Attribute | The Indices attribute MUST adhere to the glyph specification syntax as follows [M5.25] | met | GlyphMapping syntax; runs.rs `markup`; read.rs reads it back |
| M5.26 | 12.1.3 Indices Attribute | AdvanceWidth’s advance MUST be 0 or greater. | met | a step back ends the run; runs.rs `extend`; glyph_runs.rs `a_rotated_line_and_a_step_back...` |
| M5.27 | 12.1.8 xml:lang Attribute | For larger blocks of text, the producer MAY specify the xml:lang attribute on the <Canvas> element. | not reached | xml:lang on FixedPage only |
| M5.28 | 12.1.4 UnicodeString Attribute | If the Unicode string contains Unicode scalar values that require two UTF-16 code units, a cluster map with a many-to-one or many-to-many mapping MUST be specified for... | met | a surrogate pair is a (2:1) cluster; glyph_runs.rs |
| M6.1 | 13.1 <SolidColorBrush> Element | The x:Key attribute of the <SolidColorBrush> element MUST be present when the element is defined in a resource dictionary. It MUST NOT be specified outside a resource ... | not reached | no brush resource |
| M6.2 | 13.2 <ImageBrush> Element | The x:Key attribute of the <ImageBrush> element MUST be present when the element is defined in a resource dictionary. It MUST NOT be specified outside a resource dicti... | not reached | no brush resource |
| M6.3 | 13.2 <ImageBrush> Element | The image MUST refer to a JPEG, PNG, TIFF, or JPEG XR image part within the OpenXPS Document package [M6.3]. | met | PNG or JPEG part; write.rs `image_path` |
| M6.4 | 13.3 <VisualBrush> Element | The x:Key attribute of the <VisualBrush> element MUST be present when the element is defined in a resource dictionary. It MUST NOT be specified outside a resource dict... | not reached | no brush resource |
| M6.5 | 13.5 <LinearGradientBrush> Element | The x:Key attribute of the <LinearGradientBrush> element MUST be present when the element is defined in a resource dictionary. It MUST NOT be specified outside a resou... | not reached | no brush resource |
| M6.6 | 13.6 <RadialGradientBrush> Element | The x:Key attribute of the <RadialGradientBrush> element MUST be present when the element is defined in a resource dictionary. It MUST NOT be specified outside a resou... | not reached | no brush resource |
| M6.7 | 13.4 Common Attributes for Tiling Brushe | ViewboxUnits specifies the unit type for the Viewbox attribute. MUST have the value “Absolute”. | met | ViewboxUnits="Absolute"; write.rs `image_path`, `mask` |
| M6.8 | 13.4 Common Attributes for Tiling Brushe | ViewportUnits specifies the unit type for the Viewport attribute. MUST have the value “Absolute”. | met | ViewportUnits="Absolute"; write.rs |
| M7.1 | 14.2 Resources and Resource References | Individual resource values MUST be specified within a resource dictionary [M7.1]. | met | shared geometry in the page's ResourceDictionary; write.rs `write_resources` |
| M7.2 | 14.2.3 <ResourceDictionary> Element | Namespace prefixes in resource definitions MUST apply in the context of the definition, rather than in the context of the resource reference [M7.2]. | met | the x prefix declared on FixedPage, where every definition lies |
| M7.3 | 14.2.3 <ResourceDictionary> Element | An xml:lang attribute within a resource definition MUST be interpreted in the context of the resource reference, not the resource definition [M7.3]. | not reached | no xml:lang in a resource |
| M7.4 | 14.2.3.1 Remote Resource Dictionaries | A remote resource dictionary MUST follow the requirements above that apply to all resource dictionaries [M7.4]. | not reached | no remote dictionary |
| M7.5 | 14.2.3.1 Remote Resource Dictionaries | A remote resource dictionary MUST NOT contain any resource definition children that reference another remote resource dictionary [M7.5]. | not reached | no remote dictionary |
| M7.6 | 14.2.3.1 Remote Resource Dictionaries | A <ResourceDictionary> element that specifies a remote resource dictionary in its Source attribute MUST NOT contain any resource definition children [M7.6]. | not reached | no remote dictionary |
| M7.7 | 14.2.3.1 Remote Resource Dictionaries | Inline references to fonts or images in remote resource dictionary entries MUST be interpreted with the same base URI as the Remote Resource Dictionary part, not from ... | not reached | no remote dictionary |
| M7.8 | 14.2.5 Scoping Rules for Resolving Resou | A resource definition MAY reference a previously defined resource with the same name that is defined in an ancestor resource dictionary [O7.6]; the reference MUST be r... | not reached | no resource references another |
| M7.9 | 14.2.5 Scoping Rules for Resolving Resou | If a resource definition references another resource, the reference MUST be resolved in the context of the resource definition, not in the context of the resource use ... | not reached | as M7.8 |
| M7.10 | 14.2.6 Support for Markup Compatibility | If a resource dictionary contains Markup Compatibility and Extensibility elements and attributes, the processing of the Markup Compatibility and Extensibility markup M... | not reached | no markup compatibility |
| M7.11 | 14.4.1 <MatrixTransform> Element | The x:Key attribute of the <MatrixTransform> element MUST be present when the element is defined in a resource dictionary. It MUST NOT be specified outside a resource ... | not reached | no MatrixTransform resource |
| M7.12 | 14.1 Opacity | The opacity value MUST fall within the 0 (fully transparent) to 1 (fully opaque) range, inclusive [M7.12]. | met | path and run opacities are alphas in [0, 1], written only below 1; group Opacity the group's alpha; write.rs `opacity_and_transform` |
| M7.14 | 14.2 Resources and Resource References | Likewise, they MUST precede any path, glyphs, or canvas children of the <Canvas> or <FixedPage> elements [M7.14]. | met | FixedPage.Resources before the root canvas; write.rs `vector_page` |
| M8.12 | 15.1.8 ICC Profiles | For color spaces other than sRGB and scRGB, OpenXPS producers MUST provide color management using associated or embedded (for raster images) ICC profiles conforming to... | met | a non-sRGB colour is sent only as ContextColor under its profile; native.rs |
| M8.13 | 15.1.8 ICC Profiles | All ICC profiles used in OpenXPS Documents MUST be an Input profile, an Output profile, a Monitor (RGB) profile, a ColorSpace Conversion profile, or a Named Color prof... | met | class checked; native.rs `usable` and its test |
| M8.14 | 15.2 Vector Color Syntax | Real numbers specified for color channel values of scRGB and ContextColor colors MUST NOT use exponent forms of numbers [M8.14]. | met | no exponent; native.rs `context_colour` and test |
| M8.15 | 15.2.2 scRGB Color Syntax | Although alpha values smaller than 0.0 and larger than 1.0 can be specified, they MUST be clamped to the valid range from 0.0 to 1.0 before any further processing [M8.... | not reached | no scRGB |
| M8.16 | 15.2.3 Grayscale syntax | Although alpha values smaller than 0.0 and larger than 1.0 can be specified, they MUST be clamped to the valid range from 0.0 to 1.0 before any further processing [M8.... | met | opaque alpha 1 written |
| M8.17 | 15.2.3 Grayscale syntax | The context color MUST specify the matching number of channel float values [M8.17]. | met | channels equal the profile's space; native.rs `usable` |
| M8.18 | 15.2.5 N-Channel Color Syntax | Although alpha values smaller than 0.0 and larger than 1.0 can be specified, they MUST be clamped to the valid range from 0.0 to 1.0 before any further processing [M8.... | met | opaque alpha 1 |
| M8.19 | 15.2.6 Named Color Syntax | The profile MUST include an AtoB1Tag (relative colorimetric rendering intent), mapping the named color tint values to valid PCS values [M8.19] | not reached | no named colour |
| M8.20 | 15.2.6 Named Color Syntax | Although alpha values smaller than 0.0 and larger than 1.0 can be specified, they MUST be clamped to the valid range from 0.0 to 1.0 before any further processing [M8.... | not reached | no named colour |
| M8.30 | 9.1.5.1 JPEG Image Parts | If no color profile is embedded in the JPEG image or stored in a separate part associated with the JPEG image according to the mechanisms described in §15.3.7, then th... | met | a JPEG with an APP2 or EXIF marker stays PNG; jpeg.rs |
| M8.31 | 15.2.3 Grayscale syntax | Before the value is used as input for an ICC profile color transformation, it MUST be linearly scaled [with specified rounding/clipping] to the range from 0 to 255 or ... | not reached | consumer's scaling |
| M8.32 | 15.2.5 N-Channel Color Syntax | The profile MUST include the ICC-optional AToB1Tag (relative colorimetric intent) if the single color is chromatic (not neutral) [M8.32]. | met | a GRAY profile needs A2B1 or kTRC; native.rs `usable` |
| M8.33 | 15.2.6 Named Color Syntax | A named color with an associated tint LUT MUST be implemented in an OpenXPS Document using an associated ICC monochrome profile [M8.33]. | not reached | no named colour |
| M8.34 | 15.2.6 Named Color Syntax | In this case, the ICC profile MUST contain the tint LUT for a single named color [M8.34]. | not reached | no named colour |
| M8.35 | 15.2.6 Named Color Syntax | The ICC profile MUST be an ICC monochrome input or output profile [M8.35]. | not reached | no named colour |
| M8.36 | 15.2.6 Named Color Syntax | The ASCII prefix-root-suffix name of the named color MUST be encoded into the profileDescriptionTag of the ICC profile [M8.36]. | not reached | no named colour |
| M8.37 | 15.2.6 Named Color Syntax | The profile header color space signature MUST be ‘GRAY’ [M8.37]. | not reached | no named colour |
| M8.38 | 15.2.6 Named Color Syntax | Two or more named colors implemented in an OpenXPS Document using a single associated profile MUST use an ICC Named Color type profile [M8.38]. | not reached | no named colour |
| M8.39 | 15.2.6 Named Color Syntax | An ICC Named Color type profile MUST contain the namedColor2Tag including the ASCII prefixroot-suffix name for each named color [M8.39] | not reached | no named colour |
| M8.40 | 15.2.6 Named Color Syntax | The namedColor2Tag MUST be populated with the ICC PCS color value for each named color [M8.40] | not reached | no named colour |
| M8.43 | 15.3.7 Images and Color Profile Associat | A producer MUST associate or embed a usable color profile if the color rules of Table 15–3 do not guarantee appropriate color interpretation for an image [M8.43]. | met | images are sRGB PNG or a JPEG the oracle's sRGB samples equal; jpeg.rs `decode_confined` |
| M8.46 | 15.2 Vector Color Syntax | Single component integer default for vector data MUST be grayscale with the sRGB nonlinearity, black point, and white point [M8.46]. | not reached | no one-component vector colour without a profile |
| M8.47 | 15.2 Vector Color Syntax | Three component integer default for vector data MUST be sRGB [M8.47]. | met | #AARRGGBB sRGB |
| M8.48 | 15.2 Vector Color Syntax | Three component float default for vector data MUST be scRGB [M8.48]. | not reached | no scRGB |
| M8.50 | 15.2 Vector Color Syntax | N-Channel data with N <=3 and any named color data: the data of the first channel MUST be interpreted independently as grayscale. Other channels are disregarded. | not reached | no N-channel |
| M8.52 | 15.2 Vector Color Syntax | A producer MUST associate or embed a usable color profile if the color rules above do not guarantee appropriate color interpretation for the vector color content [M8.52]. | met | as M8.12 |
| M8.54 | 15.1.8 ICC Profiles | Implementations MAY act on private tags [O8.18] and MUST ignore and preserve private tags that they do not understand [M8.54]. | met | profiles copied as the document holds them |
| M8.55 | 15.2.6 Named Color Syntax | In both cases, the OpenXPS context color syntax MUST specify the matching number of tint float values [M8.55]. | not reached | no named colour |
| M8.58 | 15.1.8 ICC Profiles | Producers MUST restrict associated ICC profiles to conform to the requirements of the older ICC Color Profile specification, ICC.1:2001-04, when consumer support of th... | met | version 2 only; native.rs `usable`, test `a_version_4_profile_is_refused_by_m8_58` |
| M8.59 | 15.1.8 ICC Profiles | If a Producer includes an image with an embedded profile conforming to the requirements of ISO 15076-1, then the Producer MUST associate an ICC profile conforming to t... | not reached | no image with an embedded profile |
| M9.1 | 16.1.2 StoryFragments Part | In order to merge the table cells and rows correctly, producers MUST specify empty <TableCellStructure> elements for cells that do not break across story fragments [M9... | not reached | no document structure, story or hyperlink is written |
| M9.3 | 16.2.1 Hyperlink Activation | If a producer specifies a FixedPage.NavigateUri attribute on a <Canvas> element, consumers MUST treat all child elements of that canvas as having an associated hyperli... | not reached | no document structure, story or hyperlink is written |
| M9.4 | 16.2.1 Hyperlink Activation | Relative internal hyperlinks between FixedPage parts MUST specify, at a minimum, the named address relative to the FixedDocument part [M9.4]. | not reached | no document structure, story or hyperlink is written |
| M9.5 | 16.2.1 Hyperlink Activation | In order to be addressable by either a hyperlink or the document outline, the named address MUST appear in the <PageContent.LinkTargets> element in the fixed document ... | not reached | no document structure, story or hyperlink is written |
| M9.8 | 16.2.2 Hyperlink Addressing | Internal references MUST specify a page address relative to the fixed document sequence [M9.8]. | not reached | no document structure, story or hyperlink is written |
| M9.9 | 16.4.1 Reading Order | Although producers SHOULD reference every element of the fixed page markup in the content structure markup [S9.10], consumers MUST expose every element of the fixed pa... | not reached | no document structure, story or hyperlink is written |
| M9.10 | 16.2.3 Name Attribute | The Name attribute MUST NOT be specified on any children of a <ResourceDictionary> element [M9.10]. | not reached | no document structure, story or hyperlink is written |
| M9.11 | 16.1.1.6 <StoryFragmentReference> Elemen | The FragmentName attribute MUST be unique within the scope of the story [M9.11]. | not reached | no document structure, story or hyperlink is written |
| M9.12 | 16.1.2 StoryFragments Part | A <StoryBreak> element MUST NOT be included in a position other than the first or last child element of a <StoryFragment> element [M9.12]. | not reached | no document structure, story or hyperlink is written |
| M9.13 | 16.1.2.7 <TableRowGroupStructure> Elemen | A <TableRowGroupStructure> element is REQUIRED in order to specify a set of <TableRowStructure> elements [M9.13]. | not reached | no document structure, story or hyperlink is written |
| M9.14 | 16.2.3 Name Attribute | The Name value, if specified, MUST meet the following requirements [M9.14] | not reached | no document structure, story or hyperlink is written |
| M10.6 | 17.1.4.1 DiscardControl Part | The DiscardControl part MUST NOT reference itself. | not reached | no DiscardControl part is written |
| M10.7 | 17.1.4.1.1 <DiscardControl> Element | Therefore, the value of the SentinelPage attribute is unambiguous.) If either the Target attribute or the SentinelPage attribute contain an invalid reference (refer ou... | not reached | no DiscardControl part is written |
| M10.8 | 17.2.1 Signature Policy | All producers and consumers signing and verifying signatures for end users or applications MUST adhere to these rules consistently [M10.8] | not reached | no signature or signature definition is written |
| M10.19 | 17.2.2.2 <SignatureDefinition> Element | To link a <SignatureDefinition> to a signature, the value of the SpotID MUST be specified in the Id attribute of the corresponding <Signature> element in the Digital S... | not reached | no signature or signature definition is written |
| M10.20 | 17.2.2.3 <SpotLocation> Element | Due to space and rendering limitations, producers MUST NOT assume that consumers will use these values [M10.20]. | not reached | no signature or signature definition is written |
| M10.22 | 17.2.2.5 <SignBy> Element | The date and time MUST be specified in UTC time, using the format "Complete date plus hours, minutes and seconds" described in the W3C Note “Date and Time Formats” [M1... | not reached | no signature or signature definition is written |
| M10.23 | 17.1.4.1 DiscardControl Part | There MUST NOT be more than one DiscardControl package relationship [M10.23]. | not reached | no DiscardControl part is written |
| M10.24 | 17.1.4.1 DiscardControl Part | Each instance of a part MUST be stored as a new, uniquely named part in the package [M10.24]. | not reached | no DiscardControl part is written |
| M10.26 | 17.2.2.1 <SignatureDefinitions> Element | If the SignatureDefinitions part exists, it MUST contain only one <SignatureDefinitions> element [M10.26]. | not reached | no signature or signature definition is written |
| M10.27 | 17.2.2.2 <SignatureDefinition> Element | If the SignatureDefinitions part exists, there MUST be at least one <SignatureDefinition> element [M10.27]. | not reached | no signature or signature definition is written |
| M10.29 | 17.2.2.2 <SignatureDefinition> Element | The value of this attribute MUST be globally unique to ensure that a Signature part can be linked to only one <SignatureDefinition> element [M10.29]. | not reached | no signature or signature definition is written |
| M11.1 | 18 Rendering Rules | Producers MUST generate OpenXPS Documents that can be accurately rendered by following the rules described in this clause [M11.1]. | broken | findings 1-3: a zero-area fill, a stroked subpath of no length, a zero-length stroked segment; fixed, rendering_rules.rs |
| M11.4 | 18.1.5 Maximum Placement Error | Producers MUST NOT assume a specific placement error for curve decomposition or rely on side-effects of a specific consumer implementation [M11.4]. | met | curves are cubics stated exactly; no consumer side-effect assumed (ADR 4448's bound is the read-back's) |
| M12.8 | D.2 Content Types | The content types in the tables below MUST be used by producers without parameters [M12.8]. | met | no parameters on content types |
| M13.2 | G 3D Graphic Content | The X3D file MUST conform to one of the following standards meeting the X3D “Interoperability” conformance level [M13.2] | not reached | no 3D |
| M13.3 | G 3D Graphic Content | 3D Producers MUST use a <Brush3D> element within a <Path.Fill> element, with Markup Compatibility, to place the 3D content on a page within a defined Viewport [M13.3]. | not reached | no 3D |
| M13.4 | G 3D Graphic Content | The <AlternateContent.Fallback> element MUST contain a 2D representation for viewing and printing of the 3D content [M13.4]. | not reached | no 3D |
| M13.5 | G 3D Graphic Content | 3D Producers MUST define the AlternateContent.Fallback that is visually representative of the default 3D viewpoint [M13.5]. | not reached | no 3D |
| M13.6 | G 3D Graphic Content | Implementations that modify the 3D default viewpoint MUST update AlternateContent.Fallback to match that 3D viewpoint prior to printing or saving the file [M13.6]. | not reached | no 3D |
| M14.1 | E.1 Identification of OpenXPS Documents | To avoid conflicts between OpenXPS Documents defined in this Standard and legacy formats, producers MUST NOT create OpenXPS Documents with filenames that end in the up... | met | OpenXPS namespace and content types only |
| S1.1 | 8 OpenXPS Document Format | OpenXPS Documents MUST observe all conformance requirements [M1.1] and SHOULD observe all recommendations [S1.1] | broken | S10.2 (fixed), S10.4, S10.6, S3.1, S10.17, S11.8's dash limit, S4.1 for fills: left 6-11 |
| S2.1 | 9.1.1 Fixed Payload Relationships | It is RECOMMENDED that there be exactly one Required Resource relationship from the FixedPage part for each resource referenced from markup [S2.1]. | met | one relationship per resource: fonts and profiles by set, images de-duplicated; write.rs `write` |
| S2.4 | 2.1 Requirements Terminology | [Example: [M1.2] is a MUST requirement, [S2.4] is a SHOULD requirement, and [O3.9] is a MAY requirement. end example] | not reached | an example sentence, not a requirement |
| S2.6 | 9.1.5.1 JPEG Image Parts | It is RECOMMENDED that JPEG image part names end with the extension “.jpg” [S2.6]. | met | .jpg; names.rs JPEG_ENDING |
| S2.7 | 9.1.5.1 JPEG Image Parts | TIFF or JPEG XR images SHOULD be used instead to represent CMYK images [S2.7]. | met | four-component JPEG stays PNG; jpeg.rs |
| S2.8 | 9.1.5.2 PNG Image Parts | It is RECOMMENDED that PNG image part names end with the extension “.png” [S2.8]. | met | .png; names.rs `image` |
| S2.9 | 9.1.5.3 TIFF Image Parts | It is RECOMMENDED that TIFF image part names end with the extension ―.tif [S2.9]. | not reached | no TIFF |
| S2.12 | 9.1.5.4 JPEG XR Image Parts | It is RECOMMENDED that JPEG XR image part names end with the extension “.jxr” [S2.12]. | not reached | no JPEG XR |
| S2.13 | 9.1.6 Thumbnail Parts | It is RECOMMENDED that if thumbnails are used for pages, a thumbnail SHOULD be included for each page in the document [S2.13]. | not reached | no thumbnail part is written |
| S2.15 | 9.1.7 Font Parts | To support portability, Unicode-encoded fonts SHOULD be used (see §9.1.7.5 for additional information) [S2.15]. | met | cmap maps a glyph's one read character; font.rs |
| S2.16 | 9.1.7.2 Open Font Format Embedding | For fonts with “Installable embedding” licensing intent, producers SHOULD perform embedded font obfuscation. | not reached | no installable font |
| S2.18 | 9.1.7.2 Open Font Format Embedding | SHOULD generate a path filled with an image brush referencing an image of rendered characters [S2.18]. | met | a glyph no font holds stays a path filled as the page drew it; runs.rs GlyphAsPath |
| S2.19 | 9.1.7.3 Embedded Font Obfuscation | Although the licensing intent allows embedding of non-obfuscated fonts and installation of the font on a remote client system under certain conditions, this is NOT REC... | met | obfuscated |
| S2.20 | 9.1.7.3 Embedded Font Obfuscation | It is RECOMMENDED that the extension for TrueType fonts be “.odttf” and for TrueType collections be “.odttc” [S2.20]. | broken (deliberate) | .odttf for a CFF font: the clause names extensions for TrueType only; .odttf is the extension Windows' XPS reads, ADR 4551 |
| S2.24 | 9.2 Part Naming Recommendations | The FixedDocumentSequence part SHOULD follow the part name recommendation “/<FixedDocSeq>.fdseq” where <FixedDocSeq> is the name of the FixedDocumentSequence. The Fixe... | met | /FixedDocumentSequence.fdseq |
| S2.25 | 9.2 Part Naming Recommendations | A FixedDocument part name SHOULD contain three segments, using “/Documents/n/” in the first two segments and the extension “.fdoc” [S2.25]. | met | /Documents/1/FixedDocument.fdoc |
| S2.26 | 9.2 Part Naming Recommendations | A FixedPage part name SHOULD contain four segments, using “/Documents/n/Pages/” as the first three segments and the extension “.fpage” on the last segment [S2.26]. | met | /Documents/1/Pages/n.fpage |
| S2.27 | 9.2 Part Naming Recommendations | A resource that is specific to a particular document SHOULD have a part name that begins with the three segments “/Documents/n/Resources/” where n is the particular fi... | broken (deliberate) | images and fonts under /Resources/, shared by every document of the job (one document); left as named |
| S2.28 | 9.2 Part Naming Recommendations | Any DocumentStructure part name SHOULD contain four segments using “/Documents/n/Structure/” as the first three segments and the extension “.struct” [S2.28]. | not reached | no structure |
| S2.29 | 9.2 Part Naming Recommendations | Any StoryFragments part name SHOULD contain five segments using “/Documents/n/Structure/Fragments” as the first four segments and the extension “.frag” [S2.29]. | not reached | no structure |
| S2.30 | 9.2 Part Naming Recommendations | ICC profile part names SHOULD contain four segments, using “/Documents/n/Metadata/” as the first three segments, where n is the fixed document that uses these parts [S... | met | /Documents/1/Metadata/n.icc; native.rs `profile_part` |
| S2.31 | 9.2 Part Naming Recommendations | Thumbnail part names SHOULD contain four segments, using “/Documents/n/Metadata/” as the first three segments, where n is the fixed document that uses the thumbnail [S... | not reached | no thumbnail |
| S2.32 | 9.2 Part Naming Recommendations | PrintTicket part names associated with the entire job SHOULD be associated via relationship with the FixedDocumentSequence part and contain two segments, using “/Metad... | met | /Metadata/Job_PT.xml by relationship from the sequence |
| S2.33 | 9.2 Part Naming Recommendations | The names of any non-standard parts that are associated with a particular fixed document SHOULD follow the part name recommendation “/Documents/<n>/Other/<PartName>”, ... | not reached | no non-standard part |
| S2.37 | 9.1.5 Image Parts | For images that have a constant opacity, producers SHOULD NOT use the image format alpha channel; the Opacity attribute in the <ImageBrush> element SHOULD be used inst... | met | a constant alpha is the Opacity attribute, the PNG opaque where the image is; write.rs `image_path` |
| S3.1 | 10.3 <FixedPage> Element | Specifying a ContentBox attribute for the <FixedPage> element is RECOMMENDED. | broken | no ContentBox (left 8) |
| S3.2 | 10.3.1 BleedBox Attribute | Bleed boxes that do not satisfy the following conditions are invalid and SHOULD be ignored in favor of the default bleed box [S3.2] | not reached | no BleedBox |
| S3.3 | 10.3.2 ContentBox Attribute | Content boxes that do not satisfy the following conditions are invalid and SHOULD be ignored in favor of the default content box [S3.3] | not reached | no ContentBox |
| S4.1 | 11.2.2.1 <PathFigure> Element | Line segments and curve segments SHOULD NOT be specified as zero-length [S4.1]. | broken | zero-length segments: strokes fixed (finding 3, ADR 4783); fills left (left 11) |
| S5.1 | 12.1 <Glyphs> Element | The value SHOULD indicate that the caret cannot stop in front of most combining marks or in front of the second UTF-16 code unit of UTF-16 surrogate pairs [S5.1]. | not reached | no CaretStops |
| S5.2 | 12.1.4 UnicodeString Attribute | If producers include control marks in the Unicode string, they SHOULD include an Indices attribute to specify glyph indices and/or character-to-glyph mapping informati... | met | Indices always written |
| S5.3 | 12.1.6 IsSideways Attribute | If alternate vertical character representations are available in the font, the producer SHOULD use those and provide their glyph indices in the Indices attribute [S5.3]. | not reached | IsSideways not used: vertical glyphs are placed one run each by origin |
| S5.4 | 12.1.7 DeviceFontName Attribute | Producers SHOULD NOT produce markup that will result in different rendering between consumers using the embedded font to render and consumers using the device font to ... | not reached | no DeviceFontName |
| S5.5 | 12.1.4 UnicodeString Attribute | Specifying a Unicode string is RECOMMENDED, as it supports searching, selection, and accessibility [S5.5]. | met | UnicodeString wherever the text layer read text; runs.rs |
| S8.2 | 15.1.8 ICC Profiles | If consistency of appearance of grayscale images is important, the producer SHOULD adjust the gray tone response curve of such images before adding to the OpenXPS Docu... | not reached | no grey image profile |
| S8.8 | 15.4 Registration Marks for Color Separa | Producers SHOULD create the profile for the document registration named color in such a way that it does not lay down excessive ink when printed on a device that does ... | not reached | no registration colour |
| S8.16 | 15.2.5 N-Channel Color Syntax | If the OpenXPS system environment allows the use of ICC ISO 15076-1 profiles, the optional colorantTableTag SHOULD be included in such ISO 15076-1 profiles to indicate... | not reached | no N-channel |
| S8.19 | 15.3.7 Images and Color Profile Associat | In the absence of specific requirements the use of CGATS/SWOP TR003 2007 CMYK is RECOMMENDED [S8.19]. | not reached | no CMYK image |
| S8.22 | 15.4 Registration Marks for Color Separa | Such a document registration named color SHOULD be unique for that use in the OpenXPS Document instance[S8.22]. | not reached | no registration colour |
| S8.24 | 15.3.6 Named Color Raster Images | A producer SHOULD zero all values in the third component of the JPEG XR image plane in this 2-channel use case [S8.24]. | not reached | no JPEG XR |
| S8.26 | 15.3.5 N-channel Raster Images | A producer SHOULD zero all values in the third component of the JPEG XR image plane in this 2-channel use case [S8.26]. | not reached | no JPEG XR |
| S9.1 | 16.1.1 DocumentStructure Part | Every meaningful element in the fixed page markup SHOULD specify a Name attribute in order for the document structure markup to refer to it [S9.1]. | not reached | no document structure, story or hyperlink is written |
| S9.3 | 16.1.1 DocumentStructure Part | When referring to a <Canvas> element, producers SHOULD consider all descendant elements to be referenced in markup order [S9.3]. | not reached | no document structure, story or hyperlink is written |
| S9.5 | 16.1.2.2 <StoryFragment> Element | Producers authoring document structure information SHOULD reference every element of the fixed page markup that has semantic meaning (such as text or images) in the St... | not reached | no document structure, story or hyperlink is written |
| S9.8 | 16.2.1 Hyperlink Activation | The name SHOULD be unique within the scope of the fixed document [S9.8]. | not reached | no document structure, story or hyperlink is written |
| S9.9 | 16.2.1 Hyperlink Activation | It is RECOMMENDED that Name attribute values be unique within an entire fixed document sequence [S9.9]. | not reached | no document structure, story or hyperlink is written |
| S9.10 | 16.2.3 Name Attribute | If the Name attribute is specified, producers SHOULD also create a corresponding <LinkTarget> element in the FixedDocument part within the <PageContent> element that l... | not reached | no document structure, story or hyperlink is written |
| S9.11 | 16.2.4 FixedPage.NavigateUri Attribute | A destination in the same fixed document SHOULD be expressed as a relative URI [S9.11]. | not reached | no document structure, story or hyperlink is written |
| S9.15 | 16.4.1 Reading Order | Producers SHOULD order the markup in FixedPage parts to reflect the order in which it is intended to be read [S9.15]. | not reached | no document structure, story or hyperlink is written |
| S9.18 | 16.4.1 Reading Order | Producers SHOULD order <StoryFragment> elements in their intended reading order [S9.18]. | not reached | no document structure, story or hyperlink is written |
| S9.20 | 16.4.1 Reading Order | Producers SHOULD order <Story> elements in their intended reading order [S9.20]. | not reached | no document structure, story or hyperlink is written |
| S9.21 | 16.4.1 Reading Order | Producers SHOULD order <StoryFragmentReference> elements in their intended reading order [S9.21]. | not reached | no document structure, story or hyperlink is written |
| S9.27 | 16.4.3 Text Alternatives for Graphics an | Images and graphics SHOULD specify text alternatives for images and graphics to make this content accessible to vision-impaired individuals [S9.27]. | not reached | no document structure, story or hyperlink is written |
| S9.28 | 16.4.3 Text Alternatives for Graphics an | An image SHOULD specify the AutomationProperties.Name and AutomationProperties.HelpText attributes on the <Path> element that is filled with an <ImageBrush> [S9.28]. | not reached | no document structure, story or hyperlink is written |
| S9.29 | 16.4.3 Text Alternatives for Graphics an | A vector graphic (a collection of one or more <Path> elements representing a single drawing) SHOULD specify the AutomationProperties.Name and AutomationProperties.Help... | not reached | no document structure, story or hyperlink is written |
| S9.30 | 16.1.1 DocumentStructure Part | Children of <VisualBrush> elements SHOULD NOT be referenced by document structure markup [S9.30]. | not reached | no document structure, story or hyperlink is written |
| S10.1 | 17.1 Interleaving Optimizations | The Content Types stream SHOULD be interleaved according to the recommendations in the OPC Standard [S10.1]. | met | content types first, one piece |
| S10.2 | 17.1 Interleaving Optimizations | PrintTicket parts SHOULD be written to the package before the part to which they are attached [S10.2]. | broken | the job's ticket followed the sequence: fixed (finding 5, ADR 4785), rendering_rules.rs |
| S10.3 | 17.1 Interleaving Optimizations | The portion of the relationship data attaching the PrintTicket to a part SHOULD be written to the package before the part to which it is attached or in close proximity... | met | relationships before the part (sequence) or beside it (page) |
| S10.4 | 17.1 Interleaving Optimizations | If no PrintTicket settings are specified for a FixedDocumentSequence, FixedDocument, or FixedPage part, an empty PrintTicket part SHOULD be attached to the part, and t... | broken | the document and pages without a device profile attach no empty ticket (left 6) |
| S10.5 | 17.1 Interleaving Optimizations | The last piece of the Relationships part for a FixedPage part SHOULD be written to the package in close proximity to the first piece of the FixedPage part [S10.5]. | met | a page's relationships follow it at once |
| S10.6 | 17.1.1 Empty PrintTicket | It is RECOMMENDED that one empty PrintTicket be shared for all parts that attach an empty PrintTicket [S10.6]. | broken | as S10.4 (left 6) |
| S10.7 | 17.1.4 Consumers with Resource Constrain | Producers, such as drivers, that target such consumers SHOULD follow these steps [S10.7] | not reached | no DiscardControl part is written |
| S10.9 | 17.1.4.1.1 <DiscardControl> Element | If a <Discard> element is encountered where either or both of the Target attribute and SentinelPage attribute identify a part which has not been processed yet (is stil... | not reached | no DiscardControl part is written |
| S10.10 | 17.1.5 Interleaving Optimizations and Di | Therefore, when adding a digital signature to an interleaved package, producers of digitally signed documents that are intended for streaming consumption SHOULD add al... | not reached | no signature or signature definition is written |
| S10.17 | 17.3 Core Properties | The core properties specified in that part SHOULD refer to the entire fixed payload, including the root FixedDocumentSequence part and the compilation of all FixedDocu... | broken | no core properties part (left 10) |
| S10.20 | 17.1 Interleaving Optimizations | The relationships for the DiscardControl part and the StartPart SHOULD both be written in the first piece of the package relationship part, and that piece SHOULD be be... | not reached | no DiscardControl |
| S10.21 | 17.1 Interleaving Optimizations | The piece of the DiscardControl part that includes a Discard element with a SentinelPage attribute referencing a FixedPage part SHOULD be written to the package before... | not reached | no DiscardControl part is written |
| S11.17 | 18.3.1.2 Blending Colors | Producers SHOULD therefore either avoid such close gradient stops to the gradient end point when specifying radial gradients where the outside area is visible or avoid... | met | radial gradients with an origin on or past the ellipse are the oracle's region; gradient.rs |
| S11.27 | 18.7.1 Small Tiles | Producers SHOULD avoid producing such extreme cases and SHOULD NOT rely on any specific behavior when they do [S11.27]. | met | no tiling brush but TileMode None |
| S11.32 | 18.6.4.6 Extreme Degenerate Dash Case | Producers SHOULD NOT create files containing the extreme degenerate case of StrokeDashArray = "0 0". Such lines SHOULD be rendered as a solid line [S11.32]. | met | a dash array summing to 0 is a region (Construct::DegenerateDashes); classify.rs |
| S13.2 | G 3D Graphic Content | 3D Producers generating X3D model content SHOULD follow these rules [S13.2] | not reached | no 3D |
| S13.5 | G 3D Graphic Content | If UI controls are located outside the viewport, no resizing of viewport SHOULD cause repagination or alteration of the page fixed format [S13.5]. | not reached | no 3D |
| S14.2 | E.2 Embedding Producer Identification | This comment SHOULD include details of the organization, product, and version that created the content [S14.2] | not reached | no producer comment written (O-level E.2) |
