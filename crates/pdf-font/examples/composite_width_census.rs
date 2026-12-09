//! How far a substituted composite font's `/W` widths sit from the advances of the face drawn in
//! its place.
//!
//! The instrument `doc/todo/21` §4 names for the population ADR 0358 left outside its rule. A
//! *simple* substituted font is condensed to the widths its `/Widths` states, because Table 109
//! binds that array to the program the document meant: "[t]hese widths shall be consistent with
//! the actual widths given in the font program". A *composite* one is not: ISO 32000-2 §9.7.4.2
//! leaves it reachable only by character, through §9.10.2, and the restriction waits for a file
//! whose `/W` array and whose chosen face disagree about the same characters.
//!
//! For every `Type0` font whose descendant embeds no program and which this crate loads as
//! substituted, this walks every code the font's `CMap` makes addressable, keeps those whose CID
//! has an entry of its own in the descendant's `/W` (Table 115; `/DW` is a default and states
//! nothing about one glyph) and whose character §9.10.2 names as one character, looks that
//! character up in the chosen face's own `cmap`, and divides the stated width by the face's
//! `hmtx` advance. The median of those ratios is printed per font beside how many codes it was
//! taken over — the statistic ADR 0358's simple-font rule takes, so a font listed here at a median
//! below one is a *candidate* for the witness the todo asks for. It reads the files and the faces
//! *this machine* offers, so its output is a property of both.
//!
//! **Capacity, not incidence**, as `partial_to_unicode_census` says of itself: this crate reads no
//! content stream, so it compares every code the `/W` array covers, not the codes a page shows.
//! That matters more here than there. A CJK producer's `/W` typically states only the exceptions
//! to `/DW` — the half-width and proportional ranges of its collection — so a CJK font's median is
//! a reading of those ranges against the face's forms of the same characters, which is a
//! disagreement glyph by glyph rather than a narrower face, and its page may show none of them
//! (`noembed-identity.pdf` states CIDs 231 to 632 at 500 and shows five CIDs above 840 that take
//! `/DW`). The "agreeing" column counts the codes within one percent, which is what tells the two
//! shapes apart: a condensed face disagrees on nearly every code, a half-width range on its own.
//!
//! ```sh
//! cargo run --release -p pdf-font --example composite_width_census -- doc/pdf.js doc/corpora
//! ```

#![expect(
    clippy::print_stdout,
    reason = "an example whose whole product is a census"
)]

use std::collections::BTreeSet;

use pdf_font::{LoadedFont, composite_cmap};
use pdf_syntax::{Dictionary, Document, FileBytes, Object, ObjectId};
use read_fonts::{FontRef, TableProvider};

/// How many codes one font's `CMap` is walked for before it is declined, which is the loader's
/// own bound doubled so that no carried `CMap` is refused here.
const MAX_ADDRESSABLE_CODES: u64 = 1 << 18;

/// The lower bound of a ratio counted as the stated width and the face agreeing, its reciprocal
/// the upper: one percent, which is wider than any rounding a producer applies to a width in
/// thousandths of an em and narrower than every condensed member of a family.
const AGREEING: f32 = 0.99;

/// The fewest compared codes a median is printed for: fewer is an anecdote, not a statistic.
const MIN_COMPARED: usize = 8;

fn main() {
    let roots: Vec<String> = std::env::args().skip(1).collect();
    let roots = if roots.is_empty() {
        vec!["doc".to_owned()]
    } else {
        roots
    };
    let mut files = Vec::new();
    for root in &roots {
        collect(std::path::Path::new(root), &mut files);
    }
    files.sort();

    let mut documents = 0usize;
    let mut absent = 0usize;
    let mut substituted = 0usize;
    let mut measured = 0usize;
    let mut rows = Vec::new();

    for path in &files {
        let Ok(bytes) = FileBytes::on_disk(path) else {
            continue;
        };
        let Ok(document) = Document::open(bytes) else {
            continue;
        };
        documents = documents.saturating_add(1);
        let mut fonts = Vec::new();
        for number in document.xref().object_numbers() {
            let object = document.get(ObjectId::new(number, 0));
            collect_type0(&document, &object, &mut fonts);
        }
        for dict in fonts {
            let Some(descendant) = descendant_of(&document, &dict) else {
                continue;
            };
            if embeds_a_program(&document, &descendant) {
                continue;
            }
            absent = absent.saturating_add(1);
            let Ok(font) = LoadedFont::load(&document, &dict, "census") else {
                continue;
            };
            if !font.is_substituted() {
                continue;
            }
            substituted = substituted.saturating_add(1);
            let Some(ratios) = ratios(&document, &dict, &descendant, &font) else {
                continue;
            };
            if ratios.len() < MIN_COMPARED {
                continue;
            }
            measured = measured.saturating_add(1);
            let name = path
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned();
            let base = document
                .get_key(&dict, "BaseFont")
                .as_name()
                .map_or_else(String::new, |name| {
                    String::from_utf8_lossy(name.as_bytes()).into_owned()
                });
            // The value at a position rather than an average of two, as ADR 0358's statistic is.
            let Some(&median) = ratios.get(ratios.len().saturating_sub(1) / 2) else {
                continue;
            };
            let agreeing = ratios
                .iter()
                .filter(|ratio| (AGREEING..=1.0 / AGREEING).contains(*ratio))
                .count();
            rows.push((median, name, base, ratios.len(), agreeing));
        }
    }

    println!("{} files, {documents} opened", files.len());
    println!(
        "{absent} Type0 fonts embed no program; {substituted} of those load substituted, \
         {measured} with at least {MIN_COMPARED} codes whose /W entry and face advance compare"
    );
    rows.sort_by(|a, b| a.0.total_cmp(&b.0));
    println!("  median  codes  agreeing within 1%  document  /BaseFont");
    for (median, name, base, compared, agreeing) in rows {
        println!("  {median:6.3}  {compared:5}  {agreeing:5}  {name}  /{base}");
    }
}

/// The ratios of stated width to face advance over every code both answer, sorted.
fn ratios(
    document: &Document,
    dict: &Dictionary,
    descendant: &Dictionary,
    font: &LoadedFont,
) -> Option<Vec<f32>> {
    let stated = stated_cids(document, descendant);
    let face = FontRef::new(font.substitute_program()?).ok()?;
    let charmap = face.cmap().ok()?;
    let metrics = face.hmtx().ok()?;
    let em = f32::from(face.head().ok()?.units_per_em());
    let cmap = composite_cmap(document, dict, "census").ok()?;
    let mut out = Vec::new();
    let mut text = String::new();
    let walked = cmap.each_addressable_code(MAX_ADDRESSABLE_CODES, |code| {
        if !cmap.cid(code).is_some_and(|cid| stated.contains(&cid)) {
            return;
        }
        text.clear();
        if !font.text(code, &mut text) {
            return;
        }
        let mut characters = text.chars();
        let (Some(character), None) = (characters.next(), characters.next()) else {
            return;
        };
        let Some(glyph) = charmap.map_codepoint(character).filter(|g| g.to_u32() != 0) else {
            return;
        };
        let advance = f32::from(metrics.advance(glyph).unwrap_or(0)) / em;
        let width = font.advance(code);
        if advance > 0.0 && width > 0.0 {
            out.push(width / advance);
        }
    });
    walked.then(|| {
        out.sort_by(f32::total_cmp);
        out
    })
}

/// Every CID the descendant's `/W` gives an entry of its own (Table 115, §9.7.4.3).
///
/// Both of §9.7.4.3's forms: `c [w1 w2 …]` and `c_first c_last w`.
fn stated_cids(document: &Document, descendant: &Dictionary) -> BTreeSet<u32> {
    let mut cids = BTreeSet::new();
    let array = document.get_key(descendant, "W");
    let Some(items) = array.as_array() else {
        return cids;
    };
    let items: Vec<Object> = items.iter().map(|item| document.resolve(item)).collect();
    let as_cid = |object: &Object| object.as_integer().and_then(|n| u32::try_from(n).ok());
    let mut index = 0;
    while let Some(first) = items.get(index).and_then(as_cid) {
        match items.get(index.saturating_add(1)) {
            Some(Object::Array(widths)) => {
                let count = u32::try_from(widths.len()).unwrap_or(0);
                cids.extend((0..count).filter_map(|offset| first.checked_add(offset)));
                index = index.saturating_add(2);
            }
            Some(last) => {
                let Some(last) = as_cid(last) else { break };
                if last.saturating_sub(first) < 1 << 16 {
                    cids.extend(first..=last);
                }
                index = index.saturating_add(3);
            }
            None => break,
        }
    }
    cids
}

/// Every `Type0` dictionary inside one object, itself included.
fn collect_type0(document: &Document, object: &Object, into: &mut Vec<Dictionary>) {
    match object {
        Object::Dictionary(dict) => {
            if document
                .get_key(dict, "Subtype")
                .as_name()
                .is_some_and(|name| name.as_bytes() == b"Type0")
            {
                into.push(dict.clone());
            }
            for (_, value) in dict.iter() {
                collect_type0(document, value, into);
            }
        }
        Object::Stream(stream) => {
            for (_, value) in stream.dict.iter() {
                collect_type0(document, value, into);
            }
        }
        Object::Array(items) => {
            for item in items.iter() {
                collect_type0(document, item, into);
            }
        }
        _ => {}
    }
}

/// The first descendant, which is the only one Table 119 lets a `Type0` font have.
fn descendant_of(document: &Document, dict: &Dictionary) -> Option<Dictionary> {
    let descendants = document.get_key(dict, "DescendantFonts");
    descendants
        .as_array()
        .and_then(<[Object]>::first)
        .map(|item| document.resolve(item))
        .and_then(|item| item.as_dict().cloned())
}

/// Whether the descendant's descriptor states a program with any bytes in it (ADR 0940).
fn embeds_a_program(document: &Document, descendant: &Dictionary) -> bool {
    let descriptor = document.get_key(descendant, "FontDescriptor");
    let Some(descriptor) = descriptor.as_dict() else {
        return false;
    };
    ["FontFile", "FontFile2", "FontFile3"].iter().any(|key| {
        document
            .get_key(descriptor, key)
            .as_stream()
            .and_then(|stream| document.decoded_stream_data(stream))
            .is_some_and(|data| !data.is_empty())
    })
}

/// Every `.pdf` under `dir`, recursively.
fn collect(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect(&path, out);
        } else if path.extension().is_some_and(|ext| ext == "pdf") {
            out.push(path);
        }
    }
}
