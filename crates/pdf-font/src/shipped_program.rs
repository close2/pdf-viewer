//! The face this program ships, written as the program of a simple font the document did not
//! embed: the descriptor's numbers read off the face, the widths the page is laid out by, and the
//! encoding restated where the dictionary's kind changes.
//!
//! ISO 32000-2 §9.6.2.1's Table 109 lets one of §9.6.2.2's fourteen leave out `/FirstChar`,
//! `/LastChar`, `/Widths` and `/FontDescriptor`, and a reader then draws it from a face of its own
//! choosing — this one from [`crate::standard::shipped_face`]. A file that has to embed every font
//! it shows owes such a font a program, and the program is embedded *into a descriptor*, which the
//! file never wrote. Two writers owe it: the PDF/A conversion (`doc/questions/A47`, ADR 2146), and
//! a save that fills a field of a document claiming PDF/UA, whose `/DA` font from `/DR` is drawn
//! by the value it writes (ISO 14289-1 section 7.21.4.1, `doc/questions/A2096`). Both embed **the
//! face the viewer already draws, unmodified**, and state **the advances it is already laid out
//! at** as `/Widths`, so a reader draws the same outlines at the same positions.
//!
//! This is `pdf-font`'s because every input is: the face, the code table it is reached by, the
//! advances and the glyph names are what this crate reads a font dictionary into, and the writers
//! above it number the objects and judge what a conversion may lose (ADR 5117).
//!
//! # The two shapes the fourteen take
//!
//! Ten of the shipped faces are bare Compact Font Format programs, which §9.9's Table 124 admits
//! under the `Type1` dictionary the file wrote, as `/FontFile3` with `/Subtype /Type1C`. The four
//! Helvetica faces are Liberation Sans, a `glyf` sfnt, and Table 124 opens no key to one under a
//! `Type1` dictionary, so the dictionary is restated as the `TrueType` font §9.6.3 describes, with
//! `/FontFile2` — whose encoding [`truetype_encoding`] restates where it is not of the kind ISO
//! 19005-2 section 6.2.11.6 and ISO 14289-1 section 7.21.6 admit for a non-symbolic TrueType font.

use std::collections::{BTreeMap, BTreeSet};

use pdf_syntax::Document;
use pdf_syntax::object::{Dictionary, Name, Object, ObjectId};
use skrifa::MetadataProvider as _;
use skrifa::instance::{LocationRef, Size};
use skrifa::outline::{DrawSettings, OutlinePen};
use skrifa::raw::FontRead as _;
use skrifa::raw::ps::cff::CffFontRef;
use skrifa::raw::ps::cff::dict::{Entry, entries};

use crate::encoding::BaseEncoding;
use crate::standard::ShippedFace;
use crate::substitute::{Family, Format, Request};
use crate::{Code, LoadedFont};

/// What a standard font's dictionary is given so that the shipped face is its program.
///
/// The writer numbers three objects from it: the program stream (under [`Self::key`], with
/// [`Self::stream_subtype`] and Table 125's `/Length1` where [`Self::length1`] asks), the
/// descriptor naming it, and the font dictionary — the file's own entries with [`Self::entries`]
/// written over them and `/FontDescriptor` naming the descriptor.
#[derive(Debug, Clone)]
pub struct StandardProgram {
    /// The face's bytes, compiled into this binary and embedded unmodified.
    pub program: &'static [u8],
    /// The face, described for a person; one document shares one program stream per face.
    pub face: &'static str,
    /// Table 124's key the program goes under: `FontFile2` or `FontFile3`.
    pub key: &'static str,
    /// Table 125's `/Subtype` of a `/FontFile3` stream, `None` under `/FontFile2`.
    pub stream_subtype: Option<&'static str>,
    /// Whether the stream owes Table 125's `/Length1`, which a `/FontFile2` does.
    pub length1: bool,
    /// The descriptor, naming no program yet: the writer adds [`Self::key`].
    pub descriptor: Dictionary,
    /// What the font dictionary gains or restates besides `/FontDescriptor`: `/Subtype` where the
    /// kind changes, `/Encoding` where it is restated, and `/FirstChar`, `/LastChar`, `/Widths`.
    pub entries: Dictionary,
}

/// Why a font is not given the shipped face as its program.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum NotEmbedded {
    /// The font is not a `Type1` dictionary naming one of §9.6.2.2's fourteen with neither a
    /// descriptor nor `/Widths`: the file stated its own layout or description, which the
    /// archive's fuller construction reads and this one does not.
    #[error("the font is not one of the standard 14 stated by name alone")]
    NotStandardByName,
    /// No shipped face covers the font, or the font could not be read.
    #[error("no face this program ships draws the font")]
    NoShippedFace,
    /// The viewer draws the font from another face than the shipped one (a machine's, ADR 0270),
    /// so embedding the shipped face would change the shapes.
    #[error("the viewer draws the font from another face than the one this program ships")]
    AnotherFaceIsDrawn,
    /// A code the content shows reaches no glyph of the shipped face.
    #[error("a shown code reaches no glyph of the shipped face")]
    ShownCodeNotDrawn,
    /// The face's advance for a shown code is not the width the text is laid out by.
    #[error("the shipped face's advance for a shown code is not the width it is laid out by")]
    WidthsNotTheFaces,
    /// The face's program could not be measured for the descriptor, or is of a format no row of
    /// Table 124 opens under the dictionary this would write.
    #[error("the shipped face could not be described for embedding")]
    NotDescribed,
}

/// The shipped face as the program of the standard font `dict`, for content showing the
/// single-byte codes `shown`.
///
/// The face is the one the viewer draws the font from, refused where the viewer draws another
/// ([`LoadedFont::substitute_program`]); every shown code must reach a glyph of it, whose advance
/// agrees with the width the code is laid out at — ISO 14289-1 section 7.21.5 and ISO 19005-2
/// section 6.2.11.5 want the dictionary and the program consistent, and the face's licence
/// reserves its name for an unmodified program, so neither is restated.
///
/// # Errors
///
/// [`NotEmbedded`], naming which of the conditions above failed.
pub fn for_a_standard_font(
    document: &Document,
    dict: &Dictionary,
    name: &str,
    shown: &BTreeSet<u8>,
) -> Result<StandardProgram, NotEmbedded> {
    let subtype = document.get_key(dict, "Subtype");
    let base_font = document.get_key(dict, "BaseFont");
    let requested = base_font
        .as_name()
        // not a repair: a /BaseFont that is not UTF-8 is no standard name, and the font is refused.
        .and_then(|name| std::str::from_utf8(name.as_bytes()).ok())
        .filter(|name| crate::standard::is_standard_name(name))
        .ok_or(NotEmbedded::NotStandardByName)?;
    if subtype.as_name().map(Name::as_bytes) != Some(&b"Type1"[..])
        || !document.get_key(dict, "FontDescriptor").is_null()
        || !document.get_key(dict, "Widths").is_null()
    {
        return Err(NotEmbedded::NotStandardByName);
    }
    let face = crate::standard::shipped_face(document, dict, name)
        .map_err(|_| NotEmbedded::NoShippedFace)?;
    let source = LoadedFont::load(document, dict, name).map_err(|_| NotEmbedded::NoShippedFace)?;
    if source.substitute_program() != Some(face.program) {
        return Err(NotEmbedded::AnotherFaceIsDrawn);
    }
    for &byte in shown {
        let code = Code::single_byte(byte);
        let glyph = source
            .glyph_index(code)
            .filter(|glyph| *glyph != crate::NOTDEF_GLYPH)
            .ok_or(NotEmbedded::ShownCodeNotDrawn)?;
        let own = crate::restate::advance(face.program, face.format, glyph)
            .ok_or(NotEmbedded::ShownCodeNotDrawn)?;
        if !consistent(source.advance(code), own) {
            return Err(NotEmbedded::WidthsNotTheFaces);
        }
    }
    let symbolic = matches!(face.request.family, Family::Symbol | Family::ZapfDingbats);
    // Table 124's rows for the two formats the fourteen ship in: a bare Compact Font Format
    // program is "/FontFile3 ... Type1C" under a `Type1` dictionary, and a `glyf` sfnt is
    // `/FontFile2` under a `TrueType` one.
    let (kind, key, stream_subtype, encoding) = match face.format {
        Format::BareCff => (
            "Type1",
            "FontFile3",
            Some("Type1C"),
            symbolic.then(|| restated_encoding(&source, None, &BTreeMap::new())),
        ),
        Format::Sfnt
            if crate::embedding::sfnt_tables(face.program)
                .is_some_and(|tables| tables.carries(b"glyf")) =>
        {
            (
                "TrueType",
                "FontFile2",
                None,
                truetype_encoding(document, dict, &source),
            )
        }
        _ => return Err(NotEmbedded::NotDescribed),
    };
    let measured = Measured::of(&face).ok_or(NotEmbedded::NotDescribed)?;
    let descriptor = measured.descriptor(requested.as_bytes(), face.request, None);
    let mut entries = Dictionary::new();
    if kind != "Type1" {
        entries.insert(
            Name::new(&b"Subtype"[..]),
            Object::Name(Name::new(kind.as_bytes())),
        );
    }
    if let Some(encoding) = encoding {
        entries.insert(Name::new(&b"Encoding"[..]), Object::Dictionary(encoding));
    }
    state_widths(&mut entries, &|code| source.advance(code));
    Ok(StandardProgram {
        program: face.program,
        face: face.describe(),
        key,
        stream_subtype,
        length1: key == "FontFile2",
        descriptor,
        entries,
    })
}

/// Whether a stated width and a program's advance, in ems, are consistent: no more than one
/// thousandth of an em apart, the tolerance ISO 19005-2 section 6.2.11.5's validators read
/// "consistent" with, and ISO 14289-1 section 7.21.5 states the same requirement in the same word.
/// The margin is the operands' own `f32` rounding, four epsilons of each magnitude.
fn consistent(stated: f32, program: f32) -> bool {
    let margin =
        4.0 * f64::from(f32::EPSILON) * (f64::from(stated.abs()) + f64::from(program.abs()));
    (f64::from(stated) - f64::from(program)).abs() <= 0.001 + margin
}

/// Writes `/FirstChar`, `/LastChar` and `/Widths` into `entries` from the advance `laid_out`
/// answers for each code, in text-space units.
pub fn state_widths(entries: &mut Dictionary, laid_out: &dyn Fn(Code) -> f32) {
    let (first, last, widths) = laid_out_widths(laid_out);
    entries.insert(Name::new(&b"FirstChar"[..]), Object::Integer(first.into()));
    entries.insert(Name::new(&b"LastChar"[..]), Object::Integer(last.into()));
    entries.insert(Name::new(&b"Widths"[..]), Object::Array(widths.into()));
}

/// The PostScript name a shipped face's own program states: the `name` table's name ID 6 of an
/// sfnt program (ISO 32000-2 §9.6.3), the font name of a bare Compact Font Format program
/// (Table 109's `BaseFont` row). `None` where the program states none that a PDF name can carry
/// without a space or a control byte.
#[must_use]
pub fn postscript_name(face: &ShippedFace) -> Option<Vec<u8>> {
    let stated: Vec<u8> = match face.format {
        Format::Sfnt => {
            // not a repair: the shipped face compiled in, not a file's program.
            let font = skrifa::FontRef::new(face.program).ok()?;
            let name = font
                .localized_strings(skrifa::string::StringId::POSTSCRIPT_NAME)
                .english_or_first()?;
            name.chars().collect::<String>().into_bytes()
        }
        Format::BareCff => CffFontRef::new_cff(face.program, 0, None)
            // not a repair: the shipped face compiled in, not a file's program.
            .ok()?
            .metadata()?
            .name()?
            .as_bytes()
            .to_vec(),
    };
    (!stated.is_empty() && stated.iter().all(u8::is_ascii_graphic)).then_some(stated)
}

/// The encoding a `TrueType` restatement of this font carries: `None` for the file's own,
/// untouched, and a restated one where the file's is not of the kind ISO 19005-2 section 6.2.11.6
/// admits for a non-symbolic TrueType font.
#[must_use]
pub fn truetype_encoding(
    document: &Document,
    dict: &Dictionary,
    source: &LoadedFont,
) -> Option<Dictionary> {
    let stated = document.get_key(dict, "Encoding");
    let admitted = |name: Option<&Name>| {
        name.is_some_and(|name| matches!(name.as_bytes(), b"WinAnsiEncoding" | b"MacRomanEncoding"))
    };
    if admitted(stated.as_name())
        || stated.as_dict().is_some_and(|encoding| {
            admitted(document.get_key(encoding, "BaseEncoding").as_name())
                && differences_are_listed_names(document, encoding)
        })
    {
        return None;
    }
    Some(restated_encoding(
        source,
        Some((BaseEncoding::WinAnsi, "WinAnsiEncoding")),
        &BTreeMap::new(),
    ))
}

/// Whether every name an encoding dictionary's `/Differences` states is a row of the Adobe Glyph
/// List.
///
/// ISO 19005-2 section 6.2.11.6 and ISO 19005-4 section 6.2.10.6 let a non-symbolic TrueType font
/// state a `/Differences` array only where every glyph name in it is in the Adobe Glyph List — and
/// `.notdef`, which producers write over the codes they leave unused, is not. A `Type1` font may
/// state one freely, so the restatement as `TrueType` is where the rule first binds it, and an
/// encoding that fails it is restated rather than carried ([`restated_encoding`] names no code
/// `.notdef`). The reading is the validator's own, [`crate::encoding::is_listed`]: a name that
/// is not text is not one the list holds (`doc/adr/2278`), and nor is a name only the Adobe Glyph
/// List Specification's algorithm derives text for (`doc/adr/2540`).
fn differences_are_listed_names(document: &Document, encoding: &Dictionary) -> bool {
    let differences = document.get_key(encoding, "Differences");
    differences.as_array().is_none_or(|items| {
        items.iter().all(|item| match document.resolve(item) {
            Object::Name(name) => {
                std::str::from_utf8(name.as_bytes()).is_ok_and(crate::encoding::is_listed)
            }
            _ => true,
        })
    })
}

/// The source's code-to-name table, written as an encoding dictionary on `base`.
///
/// §9.6.5.1 makes an encoding exactly that table, so this restates it rather than changing it:
/// `/Differences` names, for every code whose glyph name the source's encoding states and the
/// base does not, the name the source gave it. With no base, every named code is listed, which is
/// what a symbolic face needs: §9.6.5.1 makes the base of a dictionary without `/BaseEncoding` the
/// *program's* built-in encoding, and the Annex D.5 and D.6 table the viewer read the source's
/// names from is not the shipped program's. A caller that embeds the result checks that each
/// name reaches the same glyph (the archive's proof does, ADR 2146).
#[must_use]
pub fn restated_encoding(
    source: &LoadedFont,
    base: Option<(BaseEncoding, &str)>,
    empty: &BTreeMap<u8, String>,
) -> Dictionary {
    let mut differences = Vec::new();
    let mut run: Option<u8> = None;
    for code in 0..=u8::MAX {
        // A code given an empty glyph names it (the archive's `empty` glyphs); every other code
        // names what it named before.
        let wanted = empty.get(&code).map(String::as_str).or_else(|| {
            source
                .selected_glyph_name(Code::single_byte(code))
                .filter(|name| !name.is_empty() && *name != ".notdef")
        });
        let Some(name) = wanted else {
            continue;
        };
        if base.is_some_and(|(base, _)| base.glyph_name(code) == name) {
            continue;
        }
        // `/Differences` restarts its count at each integer; consecutive codes share one.
        if run.and_then(|last| last.checked_add(1)) != Some(code) {
            differences.push(Object::Integer(code.into()));
        }
        differences.push(Object::Name(Name::new(name.as_bytes())));
        run = Some(code);
    }
    let mut encoding = Dictionary::new();
    encoding.insert(
        Name::new(&b"Type"[..]),
        Object::Name(Name::new(&b"Encoding"[..])),
    );
    if let Some((_, named)) = base {
        encoding.insert(
            Name::new(&b"BaseEncoding"[..]),
            Object::Name(Name::new(named.as_bytes())),
        );
    }
    if !differences.is_empty() {
        encoding.insert(
            Name::new(&b"Differences"[..]),
            Object::Array(differences.into()),
        );
    }
    encoding
}

/// `/FirstChar`, `/LastChar` and `/Widths` stating the advance the source is laid out by.
///
/// The range is every code whose advance is not the descriptor's `/MissingWidth` default of 0, so
/// a code outside it is laid out at 0 in the output exactly as in the source. A whole number of
/// glyph-space units is written as an integer, which is what the standard's own metrics are.
fn laid_out_widths(laid_out: &dyn Fn(Code) -> f32) -> (u8, u8, Vec<Object>) {
    let advance = |code: u8| laid_out(Code::single_byte(code)) * 1000.0;
    let first = (0..=u8::MAX)
        .find(|code| advance(*code) != 0.0)
        // not a repair: the first code this program states a non-zero advance for, 0 where none is.
        .unwrap_or(0);
    let last = (0..=u8::MAX)
        .rev()
        .find(|code| advance(*code) != 0.0)
        // not a repair: the last code this program states a non-zero advance for, 0 where none is.
        .unwrap_or(0);
    let widths = (first..=last)
        .map(|code| {
            let width = advance(code);
            let whole = width.round();
            if (width - whole).abs() < f32::EPSILON * width.abs().max(1.0) {
                #[expect(
                    clippy::cast_possible_truncation,
                    reason = "a glyph advance in thousandths of an em, rounded and checked whole"
                )]
                Object::Integer(whole as i64)
            } else {
                Object::Real(f64::from(width))
            }
        })
        .collect();
    (first, last.max(first), widths)
}

/// The numbers §9.8.1's Table 120 requires of a descriptor, read off one face's program.
///
/// Every one is a statement the program makes or a measurement of its outlines, in the
/// thousandths of an em §9.2.4 puts glyph space in:
///
/// - `/FontBBox`, `/ItalicAngle` and whether the face is fixed-pitch are the program's own
///   statements: a Compact Font Format Top DICT's `FontBBox`, `ItalicAngle` and `isFixedPitch`, an
///   sfnt's `head` bounding box and `post` table.
/// - `/Ascent`, `/Descent` and `/CapHeight` are measured, because Table 120 defines them as
///   measurements — "\[t]he maximum height above the baseline reached by glyphs in this font. The
///   height of glyphs for accented characters shall be excluded", "the maximum depth below the
///   baseline", "the vertical coordinate of the top of flat capital letters" — and a Compact Font
///   Format program states none of them. Over a Latin face the glyphs are those whose names the
///   Adobe Glyph List takes to a printable ASCII character, which holds no accented character and
///   every unaccented one of the standard Latin set's letters, digits and punctuation; over the two
///   symbolic faces, every glyph but `.notdef`; and the capital is `H`.
/// - `/StemV` is the Compact Font Format Private DICT's `StdVW`, the program's own statement of
///   its dominant vertical stem, and 0 for an sfnt, which states none — Table 120's own "\[a] value
///   of 0 indicates an unknown stem thickness".
#[derive(Debug, Clone, Copy)]
pub struct Measured {
    bbox: [f32; 4],
    italic_angle: f32,
    fixed_pitch: bool,
    ascent: f32,
    descent: f32,
    cap_height: Option<f32>,
    stem_v: f32,
}

impl Measured {
    /// Reads and measures one face, `None` where its program does not open.
    #[must_use]
    pub fn of(face: &ShippedFace) -> Option<Self> {
        let latin = !matches!(face.request.family, Family::Symbol | Family::ZapfDingbats);
        match face.format {
            Format::Sfnt => Self::of_sfnt(face.program, latin),
            Format::BareCff => Self::of_cff(face.program, latin),
        }
    }

    fn of_sfnt(program: &[u8], latin: bool) -> Option<Self> {
        // not a repair: the shipped face compiled in, not a file's program.
        let font = skrifa::FontRef::new(program).ok()?;
        let stated = font.metrics(Size::unscaled(), LocationRef::default());
        let units = f32::from(stated.units_per_em);
        if units <= 0.0 {
            return None;
        }
        let scale = 1000.0 / units;
        let bounds = stated.bounds?;
        let outlines = font.outline_glyphs();
        let mut extent = Extent::default();
        let mut cap_height = None;
        let charmap = font.charmap();
        let measured: Vec<(char, skrifa::GlyphId)> = if latin {
            ('!'..='~')
                .filter_map(|character| Some((character, charmap.map(character)?)))
                .collect()
        } else {
            charmap
                .mappings()
                .filter_map(|(character, glyph)| Some((char::from_u32(character)?, glyph)))
                .collect()
        };
        for (character, glyph) in measured {
            if glyph.to_u32() == 0 {
                continue;
            }
            let mut pen = Bounds::default();
            let settings = DrawSettings::unhinted(Size::unscaled(), LocationRef::default());
            // not a repair: the shipped face compiled in, not a file's program.
            outlines.get(glyph)?.draw(settings, &mut pen).ok()?;
            extent.include(&pen);
            if latin && character == 'H' {
                cap_height = pen.y_max();
            }
        }
        Some(Self {
            bbox: [bounds.x_min, bounds.y_min, bounds.x_max, bounds.y_max].map(|v| v * scale),
            italic_angle: stated.italic_angle,
            fixed_pitch: stated.is_monospace,
            ascent: extent.y_max * scale,
            descent: extent.y_min * scale,
            cap_height: cap_height.map(|height| height * scale),
            stem_v: 0.0,
        })
    }

    /// Reads and measures a bare Compact Font Format program, its Latin glyphs alone where
    /// `latin`; `None` where the program does not open.
    #[must_use]
    pub fn of_cff(program: &[u8], latin: bool) -> Option<Self> {
        // not a repair: the shipped face compiled in, not a file's program.
        let font = CffFontRef::new_cff(program, 0, None).ok()?;
        // not a repair: the shipped face compiled in, not a file's program.
        let units = f32::from(u16::try_from(font.upem()).ok()?);
        if units <= 0.0 {
            return None;
        }
        let scale = 1000.0 / units;
        let meta = font.metadata()?;
        let bbox = meta.bbox();
        let mut extent = Extent::default();
        let mut cap_height = None;
        for (glyph, sid) in font.charset()?.iter() {
            if glyph.to_u32() == 0 {
                continue;
            }
            let name = font.string(sid)?;
            let character = std::str::from_utf8(name)
                // not a repair: the shipped face compiled in, not a file's program.
                .ok()
                .and_then(skrifa::raw::ps::agl::name_to_char);
            if latin && !character.is_some_and(|it| it.is_ascii_graphic()) {
                continue;
            }
            // not a repair: the shipped face compiled in, not a file's program.
            let subfont = font.subfont(font.subfont_index(glyph)?, &[]).ok()?;
            let mut pen = Bounds::default();
            // not a repair: the shipped face compiled in, not a file's program.
            font.draw(&subfont, glyph, &[], None, &mut pen).ok()?;
            extent.include(&pen);
            if latin && character == Some('H') {
                cap_height = pen.y_max();
            }
        }
        Some(Self {
            bbox: [bbox.x_min, bbox.y_min, bbox.x_max, bbox.y_max].map(|v| v.to_f32() * scale),
            italic_angle: meta.italic_angle().to_f32(),
            fixed_pitch: meta.is_fixed_pitch(),
            ascent: extent.y_max * scale,
            descent: extent.y_min * scale,
            cap_height: cap_height.map(|height| height * scale),
            stem_v: std_vw(program).map_or(0.0, |stem| stem * scale),
        })
    }

    /// The descriptor dictionary, naming the program at `program` under the Table 124 key given
    /// with it where one is embedded; an unembedded font's descriptor names none.
    ///
    /// `/Flags` is §9.8.2's Table 121 read from the face: `FixedPitch` where the program says
    /// so, `Serif` for the face this program ships as Times, `Italic` where the program's angle is
    /// not zero, and exactly one of `Symbolic` and `Nonsymbolic` — the first for Symbol and
    /// `ZapfDingbats`, whose character sets are their own (Annex D.5, D.6), the second for a Latin
    /// face set with a Latin encoding, the reading ADR 1099's appended-page font already takes.
    #[must_use]
    pub fn descriptor(
        &self,
        font_name: &[u8],
        request: Request,
        program: Option<(&str, ObjectId)>,
    ) -> Dictionary {
        let symbolic = matches!(request.family, Family::Symbol | Family::ZapfDingbats);
        let mut flags = 0_i64;
        if self.fixed_pitch {
            flags |= 1;
        }
        if request.family == Family::Serif {
            flags |= 1 << 1;
        }
        flags |= if symbolic { 1 << 2 } else { 1 << 5 };
        if self.italic_angle != 0.0 {
            flags |= 1 << 6;
        }
        let number = |value: f32| {
            let whole = value.round();
            #[expect(
                clippy::cast_possible_truncation,
                reason = "a font metric in thousandths of an em, rounded to the whole unit a \
                          descriptor states it in and clamped far inside i64"
            )]
            // not a repair: a shipped face's metric, rounded into an integer's range.
            Object::Integer(whole.clamp(-1.0e6, 1.0e6) as i64)
        };
        let mut dict = Dictionary::new();
        dict.insert(
            Name::new(&b"Type"[..]),
            Object::Name(Name::new(&b"FontDescriptor"[..])),
        );
        dict.insert(
            Name::new(&b"FontName"[..]),
            Object::Name(Name::new(font_name)),
        );
        dict.insert(Name::new(&b"Flags"[..]), Object::Integer(flags));
        dict.insert(
            Name::new(&b"FontBBox"[..]),
            Object::Array(self.bbox.iter().map(|side| number(*side)).collect()),
        );
        dict.insert(
            Name::new(&b"ItalicAngle"[..]),
            Object::Real(f64::from(self.italic_angle)),
        );
        dict.insert(Name::new(&b"Ascent"[..]), number(self.ascent));
        dict.insert(Name::new(&b"Descent"[..]), number(self.descent));
        if let Some(cap_height) = self.cap_height {
            dict.insert(Name::new(&b"CapHeight"[..]), number(cap_height));
        }
        dict.insert(Name::new(&b"StemV"[..]), number(self.stem_v));
        if let Some((key, program)) = program {
            dict.insert(Name::new(key.as_bytes()), Object::Reference(program));
        }
        dict
    }
}

/// A Compact Font Format program's Private DICT `StdVW`, where it states one.
fn std_vw(program: &[u8]) -> Option<f32> {
    // not a repair: the shipped face compiled in, not a file's program.
    let cff = skrifa::raw::tables::cff::Cff::read(skrifa::raw::FontData::new(program)).ok()?;
    let top = cff.top_dicts().get(0)?;
    let private = entries(top, None).find_map(|entry| match entry {
        Ok(Entry::PrivateDictRange(range)) => Some(range),
        _ => None,
    })?;
    let private = program.get(private)?;
    entries(private, None).find_map(|entry| match entry {
        Ok(Entry::StdVw(stem)) => Some(stem.to_f32()),
        _ => None,
    })
}

/// The union of several glyphs' vertical extents, in the program's units.
#[derive(Default)]
struct Extent {
    y_min: f32,
    y_max: f32,
}

impl Extent {
    fn include(&mut self, glyph: &Bounds) {
        if let Some((low, high)) = glyph.vertical() {
            self.y_min = self.y_min.min(low);
            self.y_max = self.y_max.max(high);
        }
    }
}

/// One glyph's outline, followed so that its exact vertical extent can be taken.
///
/// The extent of the *shape*, not of its control points: Table 120's quantities are heights a
/// glyph reaches, and a curve's off-curve points can lie beyond what it draws. Each segment's
/// endpoints are included, and a curve's interior extremes where its derivative in `y` is zero —
/// one root for a quadratic, at most two for a cubic — which is the whole of the exact answer for
/// a polynomial segment. Followed in `f64`, as the pen's own coordinates widen to.
#[derive(Default)]
struct Bounds {
    /// The point the next segment starts from.
    at: (f64, f64),
    /// The lowest and highest any segment reaches, `None` until one is drawn.
    reached: Option<(f64, f64)>,
    /// Whether the pen moved at all: a glyph of moves alone reaches the origin's height and no
    /// other, where one that never moved draws nothing.
    moved: bool,
}

impl Bounds {
    /// The lowest and highest the shape reaches, `None` for a glyph that draws nothing.
    fn vertical(&self) -> Option<(f32, f32)> {
        if !self.moved {
            return None;
        }
        // not a repair: a glyph of moves alone reaches only the origin's height.
        let (low, high) = self.reached.unwrap_or((0.0, 0.0));
        #[expect(
            clippy::cast_possible_truncation,
            reason = "glyph coordinates in a program's own units, which an f32 holds exactly"
        )]
        Some((low as f32, high as f32))
    }

    fn y_max(&self) -> Option<f32> {
        self.vertical().map(|(_, high)| high)
    }

    /// Includes one height the shape reaches.
    fn reach(&mut self, y: f64) {
        self.reached = Some(match self.reached {
            Some((low, high)) => (low.min(y), high.max(y)),
            None => (y, y),
        });
    }

    /// Includes a segment from the current point through the control heights `controls` to `to`,
    /// at each parameter strictly inside it where the curve's height is extreme.
    fn segment(&mut self, controls: &[f64], to: (f64, f64)) {
        let from = self.at.1;
        self.reach(from);
        self.reach(to.1);
        match *controls {
            [c] => {
                // B(t) = (1-t)²·p0 + 2t(1-t)·c + t²·p1; B'(t) = 0 at t = (p0 - c) / (p0 - 2c + p1).
                let denominator = from - 2.0 * c + to.1;
                if denominator != 0.0 {
                    let t = (from - c) / denominator;
                    if t > 0.0 && t < 1.0 {
                        let u = 1.0 - t;
                        self.reach(u * u * from + 2.0 * t * u * c + t * t * to.1);
                    }
                }
            }
            [c0, c1] => {
                // B'(t)/3 = a·t² + b·t + k with these coefficients, from the cubic's control net.
                let a = -from + 3.0 * c0 - 3.0 * c1 + to.1;
                let b = 2.0 * (from - 2.0 * c0 + c1);
                let k = c0 - from;
                for t in quadratic_roots(a, b, k) {
                    if t > 0.0 && t < 1.0 {
                        let u = 1.0 - t;
                        self.reach(
                            u * u * u * from
                                + 3.0 * t * u * u * c0
                                + 3.0 * t * t * u * c1
                                + t * t * t * to.1,
                        );
                    }
                }
            }
            _ => {}
        }
        self.at = to;
    }
}

/// The real roots of `a·t² + b·t + k`, the linear case where `a` is zero, none where every
/// coefficient is.
fn quadratic_roots(a: f64, b: f64, k: f64) -> Vec<f64> {
    if a == 0.0 {
        return if b == 0.0 { Vec::new() } else { vec![-k / b] };
    }
    let discriminant = b * b - 4.0 * a * k;
    if discriminant < 0.0 {
        return Vec::new();
    }
    // The form that subtracts no two nearly equal numbers: q = -(b + sign(b)·√d) / 2, and the
    // roots are q / a and k / q.
    let q = -0.5 * (b + b.signum() * discriminant.sqrt());
    let mut roots = vec![q / a];
    if q != 0.0 {
        roots.push(k / q);
    }
    roots
}

impl OutlinePen for Bounds {
    fn move_to(&mut self, x: f32, y: f32) {
        self.moved = true;
        self.at = (f64::from(x), f64::from(y));
    }
    fn line_to(&mut self, x: f32, y: f32) {
        self.segment(&[], (f64::from(x), f64::from(y)));
    }
    fn quad_to(&mut self, _cx: f32, cy: f32, x: f32, y: f32) {
        self.segment(&[f64::from(cy)], (f64::from(x), f64::from(y)));
    }
    fn curve_to(&mut self, _cx0: f32, cy0: f32, _cx1: f32, cy1: f32, x: f32, y: f32) {
        self.segment(
            &[f64::from(cy0), f64::from(cy1)],
            (f64::from(x), f64::from(y)),
        );
    }
    fn close(&mut self) {}
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use pdf_syntax::object::Object;

    use super::{NotEmbedded, for_a_standard_font};
    use crate::fixture::font_dictionary;

    /// Table 124's two rows for the shapes the fourteen ship in: Helvetica's `glyf` face under a
    /// `TrueType` dictionary and `/FontFile2` with `/Length1`, Times' bare Compact Font Format
    /// program under the `Type1` one and `/FontFile3` `/Type1C`. Both state the widths the text is
    /// laid out by, which are the standard's published metrics (Helvetica's `A` is 667).
    #[test]
    fn each_shape_of_the_fourteen_takes_its_table_124_row() {
        let shown: BTreeSet<u8> = b"Ab".iter().copied().collect();
        let (document, dict) = font_dictionary("/BaseFont /Helvetica");
        let sans = for_a_standard_font(&document, &dict, "F1", &shown).expect("Helvetica");
        assert_eq!(
            (sans.key, sans.stream_subtype, sans.length1),
            ("FontFile2", None, true)
        );
        assert_eq!(
            sans.entries
                .get("Subtype")
                .and_then(Object::as_name)
                .map(pdf_syntax::Name::as_bytes),
            Some(&b"TrueType"[..])
        );
        let first = sans.entries.get("FirstChar").and_then(Object::as_integer);
        let widths = sans
            .entries
            .get("Widths")
            .and_then(Object::as_array)
            .expect("widths");
        let a = usize::try_from(i64::from(b'A') - first.expect("a first code")).expect("in range");
        assert_eq!(widths.get(a).and_then(Object::as_integer), Some(667));

        let (document, dict) = font_dictionary("/BaseFont /Times-Roman");
        let serif = for_a_standard_font(&document, &dict, "F1", &shown).expect("Times");
        assert_eq!(
            (serif.key, serif.stream_subtype, serif.length1),
            ("FontFile3", Some("Type1C"), false)
        );
        assert!(
            serif.entries.get("Subtype").is_none(),
            "the Type1 dictionary stays"
        );
    }

    /// A font that is not one of the fourteen named alone is the archive's fuller construction's
    /// or nobody's: a name §9.6.2.2 does not list, or a standard name whose file states its own
    /// widths, is refused by name.
    #[test]
    fn a_font_not_stated_by_a_standard_name_alone_is_refused() {
        let shown = BTreeSet::from(*b"A");
        for entries in [
            "/BaseFont /Arial",
            "/BaseFont /Helvetica /FirstChar 65 /LastChar 65 /Widths [600]",
        ] {
            let (document, dict) = font_dictionary(entries);
            assert_eq!(
                for_a_standard_font(&document, &dict, "F1", &shown).err(),
                Some(NotEmbedded::NotStandardByName),
                "{entries}"
            );
        }
    }
}
