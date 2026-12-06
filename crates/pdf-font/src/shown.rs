//! What a font's embedded program makes of the codes a content stream showed with it, for the
//! rules ISO 19005 and ISO 14289 state alike: that a program used for rendering is embedded and
//! defines every glyph shown, that no code shown selects `.notdef`, that the widths the dictionary
//! states agree with the program's, and that a `/CharSet` or a `/CIDSet` lists what the program
//! holds.
//!
//! `pdf-archive`'s PDF/A rules and `pdf-model`'s PDF/UA check both read these, each with its own
//! population, clauses and report (ADR 4686, after ADR 4649's [`crate::stated`]): a reading of a
//! program held twice would drift, and a validator that said a font met one standard's width rule
//! and failed the same sentence in the other's would be wrong once.

use std::collections::BTreeSet;

use pdf_syntax::lexer::{Lexer, Token};
use pdf_syntax::{Dictionary, Document, Object, ObjectId};

use crate::stated::{carries_a_program, descendant, descriptor, subtype};
use crate::{Code, LoadedFont, NOTDEF_GLYPH};

/// The one name ISO 32000-2 §9.8.1's `/CharSet` need not list: `.notdef`, which every program
/// holds and no conforming writer lists.
pub const OMITTED_FROM_CHARSET: &str = ".notdef";

/// What both families of standards mean by consistent widths: a difference of no more than a
/// thousandth of a text-space unit (ISO 19005-2 section 6.2.11.5, ISO 14289-1 section 7.21.5,
/// ISO 14289-2 section 8.4.5.6).
pub const CONSISTENT: f64 = 0.001;

/// Whether two widths, in text-space units, differ by no more than [`CONSISTENT`].
///
/// Both arrive as `f32`, which holds no thousandth exactly: a dictionary's 544 and a program's
/// 543 at the usual `0.001` matrix are stored as 0.544 and 0.543 and subtract to 0.00100005, so a
/// one-unit difference — exactly the thousandth the clauses allow — would be reported. The margin
/// is the operands' own rounding, four `f32` epsilons of each magnitude, about 2.4e-7 of a unit
/// for a width of 0.5: a thousand times below the tolerance it widens.
#[must_use]
pub fn consistent(stated: f32, program: f32) -> bool {
    let margin =
        4.0 * f64::from(f32::EPSILON) * (f64::from(stated.abs()) + f64::from(program.abs()));
    (f64::from(stated) - f64::from(program)).abs() <= CONSISTENT + margin
}

/// Whether a font's program is embedded, read from its dictionaries (ISO 32000-2 §9.9).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Embedding {
    /// A Type 3 font, whose glyphs are content streams in its own dictionary (§9.6.4).
    Type3,
    /// The font, or a `Type0` font's descendant, has no font descriptor — so no program; the
    /// fourteen standard fonts have no exemption from the rules that read this.
    NoDescriptor,
    /// The descriptor names none of `/FontFile`, `/FontFile2` and `/FontFile3`.
    NoProgram,
    /// A program is named.
    Embedded,
    /// The font states no `/Subtype`, or a `Type0` font names no descendant this reading can
    /// follow; nothing is said of it.
    Unread,
}

/// How a font's program is embedded, as [`Embedding`] says.
#[must_use]
pub fn embedding(document: &Document, font: &Dictionary) -> Embedding {
    let Some(kind) = subtype(document, font) else {
        return Embedding::Unread;
    };
    if kind == "Type3" {
        return Embedding::Type3;
    }
    let holder = if kind == "Type0" {
        match descendant(document, font) {
            Some((_, dict)) => dict,
            None => return Embedding::Unread,
        }
    } else {
        font.clone()
    };
    match descriptor(document, &holder) {
        None => Embedding::NoDescriptor,
        Some(descriptor) if !carries_a_program(document, &descriptor) => Embedding::NoProgram,
        Some(_) => Embedding::Embedded,
    }
}

/// One font loaded from **its own embedded program**, or nothing.
///
/// Each condition keeps a report honest rather than thorough. A font with no embedded program is
/// passed over, because `pdf-font` substitutes a system face for one and the glyphs a substitute
/// happens to have are a fact about this machine; whether it should have been embedded is
/// [`embedding`]'s question. A substituted or refused font is passed over because substitution
/// means the embedded program could not be read — a statement about this reader, not about the
/// file. A Type 3 font is passed over because it has no program for a glyph to be absent from.
#[must_use]
pub fn with_its_own_program(
    document: &Document,
    font: &Dictionary,
    name: &str,
) -> Option<LoadedFont> {
    if embedding(document, font) != Embedding::Embedded {
        return None;
    }
    // not a repair: a font this reader refuses answers None; nothing is put in its place.
    let loaded = LoadedFont::load(document, font, name).ok()?;
    (!loaded.is_substituted()).then_some(loaded)
}

/// The descriptor key and the object of a font descriptor's embedded program.
#[must_use]
pub fn embedded_under(
    document: &Document,
    descriptor: &Dictionary,
) -> Option<(&'static str, ObjectId)> {
    ["FontFile", "FontFile2", "FontFile3"]
        .into_iter()
        .find_map(|key| {
            let at = descriptor.get(key).and_then(Object::as_reference)?;
            matches!(document.get(at), Object::Stream(_)).then_some((key, at))
        })
}

/// How many glyphs the program a font renders from holds, where its format states the count.
///
/// A glyph index is a position in the program, so one at or past the count names no glyph the
/// program defines: ISO 32000-2 §9.7.4.2 lets a `/CIDToGIDMap` send a CID to any index. The count
/// is the program's own statement — `maxp`'s for an sfnt, the `CharStrings` INDEX's length for a
/// bare CFF ([`crate::embedding::glyph_count`]); a Type 1 program states none.
#[must_use]
pub fn program_glyph_count(document: &Document, font: &Dictionary) -> Option<u32> {
    let holder = if subtype(document, font).as_deref() == Some("Type0") {
        descendant(document, font)?.1
    } else {
        font.clone()
    };
    let descriptor = descriptor(document, &holder)?;
    let (_, at) = embedded_under(document, &descriptor)?;
    let Object::Stream(stream) = document.get(at) else {
        return None;
    };
    let program = document.decoded_stream_data(&stream)?;
    let format = crate::standard::program_format(&program)?;
    crate::embedding::glyph_count(&program, format).map(u32::from)
}

/// How a code shown with a font referenced `.notdef`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NotdefReference {
    /// The code selects CID 0, which ISO 32000-2 §9.7.4.2 makes "analogous to the .notdef
    /// character name in simple fonts", whatever glyph a `/CIDToGIDMap` sends it to.
    Cid0,
    /// The code's glyph selection lands on glyph 0.
    Glyph0,
}

/// Whether `code` references `.notdef` in `font`, and how.
///
/// The CID read is [`LoadedFont::drawn_cid`], the one whose glyph is drawn once §9.7.6.3's
/// fallbacks are taken, so a code that ends on CID 0 by a fallback is a reference as surely as
/// one the `CMap` maps there. A code that reaches no glyph at all is not answered: that means this
/// reader's selection ended nowhere, and naming the file for it would report our gap as the
/// producer's fault.
#[must_use]
pub fn notdef_reference(font: &LoadedFont, code: Code) -> Option<NotdefReference> {
    if font.drawn_cid(code) == Some(0) {
        Some(NotdefReference::Cid0)
    } else if font.glyph_index(code) == Some(NOTDEF_GLYPH) {
        Some(NotdefReference::Glyph0)
    } else {
        None
    }
}

/// Whether `font`'s program defines the glyph `code` selects: a glyph other than `.notdef`, and
/// inside the program's count where `glyphs` states one ([`program_glyph_count`]).
#[must_use]
pub fn defines(font: &LoadedFont, glyphs: Option<u32>, code: Code) -> bool {
    font.glyph_index(code).is_some_and(|glyph| {
        glyph != NOTDEF_GLYPH && glyphs.is_none_or(|count| u32::from(glyph) < count)
    })
}

/// A code whose width the dictionary and the embedded program state differently.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WidthDisagreement {
    /// The width the dictionary states, in text-space units.
    pub stated: f32,
    /// The width the program states, in text-space units.
    pub program: f32,
    /// Whether the program's width is an OpenType program's CFF table's charstring width rather
    /// than its `hmtx` advance.
    pub charstring: bool,
}

/// Whether the width `font`'s dictionary states for `code` disagrees with its program's, by more
/// than [`consistent`] allows — the program's advance first, then an OpenType program's CFF
/// charstring width.
#[must_use]
pub fn width_disagreement(font: &LoadedFont, code: Code) -> Option<WidthDisagreement> {
    let program = font.program_advance(code)?;
    let stated = font.advance(code);
    if !consistent(stated, program) {
        return Some(WidthDisagreement {
            stated,
            program,
            charstring: false,
        });
    }
    let charstring = font.program_charstring_advance(code)?;
    (!consistent(stated, charstring)).then_some(WidthDisagreement {
        stated,
        program: charstring,
        charstring: true,
    })
}

/// The names a `/CharSet` string lists, read as the PDF name syntax ISO 32000-2 §9.8.1 requires
/// it to be.
#[must_use]
pub fn charset_names(bytes: &[u8]) -> Option<BTreeSet<String>> {
    let mut lexer = Lexer::new(bytes);
    let mut names = BTreeSet::new();
    while let Some(token) = lexer.next_token() {
        if let Token::Name(name) = token {
            names.insert(String::from_utf8_lossy(&name).into_owned());
        }
    }
    (!names.is_empty()).then_some(names)
}

/// The glyph names a Type 1 font's program holds and its descriptor's `/CharSet` does not list,
/// `.notdef` aside; `None` where the font is not Type 1, states no `/CharSet`, or its program
/// cannot be read.
#[must_use]
pub fn charset_omissions(document: &Document, font: &Dictionary) -> Option<Vec<String>> {
    if !matches!(
        subtype(document, font).as_deref(),
        Some("Type1" | "MMType1")
    ) {
        return None;
    }
    let descriptor = descriptor(document, font)?;
    let stated = document
        .get_key(&descriptor, "CharSet")
        .as_string()
        .and_then(|bytes| {
            if bytes
                .iter()
                .all(|byte| pdf_syntax::lexer::is_whitespace(*byte))
            {
                Some(BTreeSet::new())
            } else {
                charset_names(bytes)
            }
        })?;
    // not a repair: a font this reader refuses answers None; nothing is put in its place.
    let loaded = LoadedFont::load(document, font, "CharSet").ok()?;
    let present = loaded.program_glyph_names()?;
    Some(
        present
            .into_iter()
            .filter(|name| name != OMITTED_FROM_CHARSET && !stated.contains(name))
            .collect(),
    )
}

/// How a `/CIDSet` and the program it describes disagree.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CidSetDisagreement {
    /// CIDs the program holds that the set leaves unmarked.
    pub unmarked: Vec<u16>,
    /// CIDs the set marks that the program does not hold.
    pub absent: Vec<u16>,
}

/// How a `Type0` font's descendant's `/CIDSet` disagrees with the CIDs its program holds; `None`
/// where the font is not `Type0`, states no `/CIDSet`, or its program or map cannot be read.
#[must_use]
pub fn cidset_disagreement(document: &Document, font: &Dictionary) -> Option<CidSetDisagreement> {
    if subtype(document, font).as_deref() != Some("Type0") {
        return None;
    }
    let (_, cid_font) = descendant(document, font)?;
    let map = match document.get_key(&cid_font, "CIDToGIDMap") {
        Object::Null => None,
        Object::Name(name) if name.as_bytes() == b"Identity" => None,
        Object::Stream(map) if subtype(document, &cid_font).as_deref() == Some("CIDFontType2") => {
            Some(document.decoded_stream_data(&map)?)
        }
        _ => return None,
    };
    let descriptor = descriptor(document, &cid_font)?;
    let Object::Stream(stream) = document.get_key(&descriptor, "CIDSet") else {
        return None;
    };
    let bits = document.decoded_stream_data(&stream)?;
    // not a repair: a font this reader refuses answers None; nothing is put in its place.
    let loaded = LoadedFont::load(document, font, "CIDSet").ok()?;
    let glyphs = loaded.program_character_identifiers()?;
    let present = match map {
        None => glyphs,
        Some(map) => present_under_a_map_stream(&map, &glyphs),
    };
    let marked = |cid: u16| {
        let at = usize::from(cid) / 8;
        let bit = 7u32.saturating_sub(u32::from(cid) % 8);
        bits.get(at).is_some_and(|byte| byte & (1u8 << bit) != 0)
    };
    Some(CidSetDisagreement {
        unmarked: present
            .iter()
            .copied()
            .filter(|cid| !marked(*cid))
            .collect(),
        absent: marked_but_absent(&bits, &present),
    })
}

/// The CIDs a `/CIDSet`'s bits mark that `present` does not hold, in order.
#[must_use]
pub fn marked_but_absent(bits: &[u8], present: &[u16]) -> Vec<u16> {
    bits.iter()
        .enumerate()
        .flat_map(|(at, byte)| {
            (0..8_usize)
                .filter(move |bit| byte & (0x80_u8 >> bit) != 0)
                .map(move |bit| at.saturating_mul(8).saturating_add(bit))
        })
        // not a repair: ISO 32000-2 Annex C limits a CID to 65 535, so a bit past it names no CID
        // and the reading stops there.
        .map_while(|cid| u16::try_from(cid).ok())
        .filter(|cid| present.binary_search(cid).is_err())
        .collect()
}

/// The CIDs a `/CIDToGIDMap` stream sends to a glyph the program holds (ISO 32000-2 §9.7.4.2:
/// two bytes per CID, the glyph index high byte first).
#[must_use]
pub fn present_under_a_map_stream(map: &[u8], glyphs: &[u16]) -> Vec<u16> {
    let (pairs, _) = map.as_chunks::<2>();
    pairs
        .iter()
        .enumerate()
        .filter(|(_, pair)| glyphs.binary_search(&u16::from_be_bytes(**pair)).is_ok())
        // not a repair: ISO 32000-2 Annex C limits a CID to 65 535, so a map entry past it names
        // no CID.
        .filter_map(|(cid, _)| u16::try_from(cid).ok())
        .collect()
}

/// The codes a Type 3 font's `/Encoding` `/Differences` sends to `.notdef` (ISO 32000-2 §9.6.4:
/// a Type 3 font has no program and no glyph 0, and is asked by name).
#[must_use]
pub fn type3_notdef_codes(document: &Document, font: &Dictionary) -> BTreeSet<i64> {
    type3_encoding(document, font)
        .into_iter()
        .filter(|(_, name)| name == ".notdef")
        .map(|(code, _)| code)
        .collect()
}

/// A Type 3 font's `/Encoding` `/Differences`, each code with the glyph name it states.
#[must_use]
pub fn type3_encoding(document: &Document, font: &Dictionary) -> Vec<(i64, String)> {
    let mut out = Vec::new();
    let encoding = document.get_key(font, "Encoding");
    let Some(encoding) = encoding.as_dict() else {
        return out;
    };
    let differences = document.get_key(encoding, "Differences");
    let Some(items) = differences.as_array() else {
        return out;
    };
    let mut code = 0_i64;
    for item in items {
        match document.resolve(item) {
            Object::Integer(next) => code = next,
            Object::Name(name) => {
                out.push((code, String::from_utf8_lossy(name.as_bytes()).into_owned()));
                code = code.saturating_add(1);
            }
            _ => {}
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_thousandth_of_a_unit_is_consistent_and_two_are_not() {
        assert!(consistent(0.544, 0.543));
        assert!(!consistent(0.545, 0.543));
    }

    #[test]
    fn a_cid_set_is_read_most_significant_bit_first() {
        // CIDs 0 and 9 marked: 0x80 then 0x40.
        assert_eq!(marked_but_absent(&[0x80, 0x40], &[0]), [9]);
        assert_eq!(marked_but_absent(&[0x80, 0x40], &[0, 9]), Vec::<u16>::new());
    }

    #[test]
    fn a_map_stream_keeps_the_cids_whose_glyph_the_program_holds() {
        // CID 0 -> glyph 0, CID 1 -> glyph 5, CID 2 -> glyph 7.
        let map = [0, 0, 0, 5, 0, 7];
        assert_eq!(present_under_a_map_stream(&map, &[0, 7]), [0, 2]);
    }

    #[test]
    fn a_char_set_lists_names_as_name_syntax() {
        let names = charset_names(b"/A/B /space").expect("three names");
        assert_eq!(names.len(), 3);
        assert!(names.contains("space"));
        assert!(charset_names(b"  ").is_none());
    }
}
