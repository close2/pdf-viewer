//! A font descriptor's `/Ascent` and `/Descent` written as the font states them, where the file
//! departs from ISO 32000-2 §9.8.1's Table 120 (ADR 6493, ADR 6494).
//!
//! `pdf_font` logs two departures of a descriptor's extent, and `pdf_archive` holds both to ISO
//! 19005-2 and ISO 19005-4 section 5.1, whose answer is the whole-file rewrite (ADR 3521). This
//! module says what that rewrite writes in their place:
//!
//! - **A `/Descent` above zero** (`font/descent-positive`). Table 120, as Issue #190 corrects it,
//!   has the value be a number less than or equal to zero, and the reader reads one above zero as
//!   the depth it states with that sign put back (`pdf_font::measured_extent`). It is written as
//!   that depth: the producer's own measurement in the sign the table states, which is the reading
//!   this viewer already gives it, as the rewrite writes every other repaired reading.
//! - **An `/Ascent` or `/Descent` left out, or stated as no number, in the descriptor of a font
//!   other than Type 3** (`font/descriptor-extent-unstated`). Table 120 requires both of such a
//!   font. The reader reads the em box in their place, which is §9.2.2's nominal line and no
//!   statement about this face, so it is not what is written. What is written is **the embedded
//!   program's own statement**: an sfnt program's `hhea` ascender and descender, the face's
//!   typographic ascent and descent, scaled from its em to §9.2.4's thousandths. The entry the
//!   producer did state stays its own.
//!
//! **That second answer is mechanical only because the program states it.** A number the face's
//! designer wrote into the program is carried into the dictionary that describes the program, and
//! nothing is decided on the way. A Type 1 program and a bare CFF one state no such pair, and a
//! pair measured off their outlines would be this converter deciding which glyphs are the accented
//! characters Table 120 excludes — a reading, not a restatement. So a descriptor whose program is
//! of either kind, or which embeds none, or whose program states a descender above its baseline,
//! is not written here, and the output's own check refuses the conversion naming the class
//! (ADR 3521).
//!
//! **A program this conversion embeds states it too.** Where the conversion embeds a substitute
//! into a copy of the file's own descriptor, that copy is written with the same two answers, the
//! second read from the program now in the file ([`written_over`], ADR 6573): the number is still
//! the designer's, of the program the descriptor describes.

use std::collections::BTreeMap;

use pdf_syntax::Document;
use pdf_syntax::object::{Dictionary, Name, Object, ObjectId};

/// The entries each font descriptor is written with, by the descriptor's object.
pub(crate) type Restated = BTreeMap<ObjectId, Dictionary>;

/// Every font descriptor a `/Type /Font` object names whose extent departs from Table 120, with
/// the entries the rewrite writes into it.
///
/// A descriptor written directly inside a font has no object to write at, and Table 109 and Table
/// 117 make the entry an indirect reference; such a font is left to the output's own check.
pub(super) fn restated(document: &Document) -> Restated {
    let mut found = Restated::new();
    for number in document.xref().object_numbers() {
        let font = document.get(document.defined_id(number));
        let Some(font) = font.as_dict() else {
            continue;
        };
        if document
            .get_key(font, "Type")
            .as_name()
            .is_none_or(|name| name.as_bytes() != b"Font")
        {
            continue;
        }
        let Some(at) = font.get("FontDescriptor").and_then(Object::as_reference) else {
            continue;
        };
        let descriptor = document.get(at);
        let Some(descriptor) = descriptor.as_dict() else {
            continue;
        };
        let required = document
            .get_key(font, "Subtype")
            .as_name()
            .is_none_or(|subtype| subtype.as_bytes() != b"Type3");
        let entries = entries(document, descriptor, required);
        if !entries.is_empty() {
            found.insert(at, entries);
        }
    }
    found
}

/// The entries `descriptor` is written with: its `/Descent` above zero as the depth it states,
/// and, where `required`, each entry it leaves unstated as its program states it.
fn entries(document: &Document, descriptor: &Dictionary, required: bool) -> Dictionary {
    stated(document, descriptor, || {
        required
            .then(|| program_extent(document, descriptor))
            .flatten()
    })
}

/// The entries a copy of `descriptor` is written with once `program`, the sfnt program this
/// conversion embeds into it, replaces whatever program it named: [`entries`]' two answers, each
/// unstated entry read from `program`'s `hhea` table (ADR 6573).
///
/// A copy is only ever made of a font that embeds a program, so never of a Type 3 font's
/// descriptor, and Table 120 requires both entries of it. A bare CFF program states no pair, and
/// the copy is then written without one, for the output's own check to refuse by the class's name.
pub(crate) fn written_over(
    document: &Document,
    descriptor: &Dictionary,
    program: &[u8],
) -> Dictionary {
    stated(document, descriptor, || sfnt_extent(program))
}

/// The entries `descriptor` is written with, where `extent` reads the ascender and descender its
/// program states.
fn stated(
    document: &Document,
    descriptor: &Dictionary,
    extent: impl FnOnce() -> Option<(f64, f64)>,
) -> Dictionary {
    let mut entries = Dictionary::new();
    let ascent = document.get_key(descriptor, "Ascent");
    let descent = document.get_key(descriptor, "Descent");
    if let Some(depth) = depth_put_back(&descent) {
        entries.insert(Name::new(&b"Descent"[..]), depth);
    }
    if (ascent.as_number().is_none() || descent.as_number().is_none())
        && let Some((ascender, descender)) = extent()
    {
        if ascent.as_number().is_none() {
            entries.insert(Name::new(&b"Ascent"[..]), Object::Real(ascender));
        }
        if descent.as_number().is_none() {
            entries.insert(Name::new(&b"Descent"[..]), Object::Real(descender));
        }
    }
    entries
}

/// A `/Descent` above zero written below it, in the number's own type; `None` for any other.
fn depth_put_back(descent: &Object) -> Option<Object> {
    match descent {
        Object::Integer(value) if *value > 0 => value.checked_neg().map(Object::Integer),
        Object::Real(value) if *value > 0.0 => Some(Object::Real(-value)),
        _ => None,
    }
}

/// The ascender and descender the `hhea` table of the sfnt program `descriptor` embeds states, in
/// thousandths of an em, or `None` where it embeds no such program or states a descender above
/// the baseline, which Table 120's `/Descent` cannot carry.
///
/// `/FontFile2` holds a TrueType program and `/FontFile3` an OpenType one where its `/Subtype`
/// says so (§9.9's Table 124); a bare CFF program under `/FontFile3` is no sfnt and reads as
/// none. `hhea` is a table every sfnt program carries, since its horizontal metrics are read
/// through it.
fn program_extent(document: &Document, descriptor: &Dictionary) -> Option<(f64, f64)> {
    let data = ["FontFile2", "FontFile3"].into_iter().find_map(|key| {
        let Object::Stream(stream) = document.get_key(descriptor, key) else {
            return None;
        };
        document.decoded_stream_data(&stream)
    })?;
    sfnt_extent(&data)
}

/// The ascender and descender the `hhea` table of the sfnt program `data` states, in thousandths
/// of an em, or `None` where `data` is no sfnt program or states a descender above the baseline.
fn sfnt_extent(data: &[u8]) -> Option<(f64, f64)> {
    use skrifa::raw::TableProvider as _;

    let program = skrifa::FontRef::new(data).ok()?;
    let units = f64::from(program.head().ok()?.units_per_em());
    let hhea = program.hhea().ok()?;
    let (ascender, descender) = (hhea.ascender().to_i16(), hhea.descender().to_i16());
    if units <= 0.0 || descender > 0 {
        return None;
    }
    let thousandths = |value: i16| f64::from(value) * 1000.0 / units;
    Some((thousandths(ascender), thousandths(descender)))
}

#[cfg(test)]
mod tests {
    use super::depth_put_back;
    use pdf_syntax::object::Object;

    /// Issue #190's ceiling is zero: a depth above it is written below it in the type it was
    /// stated in, and zero or a depth already below stays as written.
    #[test]
    fn a_depth_above_zero_is_put_below_it_in_its_own_type() {
        assert_eq!(
            depth_put_back(&Object::Integer(211)),
            Some(Object::Integer(-211))
        );
        assert_eq!(
            depth_put_back(&Object::Real(211.5)),
            Some(Object::Real(-211.5))
        );
        assert_eq!(depth_put_back(&Object::Integer(0)), None);
        assert_eq!(depth_put_back(&Object::Integer(-211)), None);
        assert_eq!(depth_put_back(&Object::Null), None);
    }
}
