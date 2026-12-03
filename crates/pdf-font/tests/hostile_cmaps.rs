//! A `/UseCMap` chain that names a map already in it (review 2492's U14; the walk is review 2498's
//! construction C2, ADR 4395).
//!
//! §9.10.3's `/UseCMap` names "another `ToUnicode` `CMap`" a map builds on, and §9.7.5.3's names
//! the `CMap` an `/Encoding` builds on. A chain that returns to a map in it builds on nothing the
//! clause describes. It was followed by depth alone, four levels, so a stream naming itself was
//! decoded five times, and the `/ToUnicode` reported as past a bound with a map of five copies of
//! itself: the wrong defect, and the work four times over.

#![expect(
    clippy::expect_used,
    reason = "test code: a fixture that does not open is a broken test, and saying so is its failure"
)]

use pdf_syntax::{Document, ObjectId};

/// A file whose objects are `bodies`, numbered from 1, read by the cross-reference scan.
fn document(bodies: &[Vec<u8>]) -> Document {
    let mut pdf = b"%PDF-1.7\n".to_vec();
    for (number, body) in (1_u32..).zip(bodies) {
        pdf.extend_from_slice(format!("{number} 0 obj\n").as_bytes());
        pdf.extend_from_slice(body);
        pdf.extend_from_slice(b"\nendobj\n");
    }
    pdf.extend_from_slice(b"%%EOF\n");
    Document::open(pdf).expect("a scan finds the objects")
}

/// A `ToUnicode` `CMap` stream mapping code 41 to `A`, with `entries` in its dictionary.
fn to_unicode_stream(entries: &str) -> Vec<u8> {
    let data = "/CIDInit /ProcSet findresource begin\n12 dict begin\nbegincmap\n\
                1 begincodespacerange\n<00> <FF>\nendcodespacerange\n\
                1 beginbfchar\n<41> <0041>\nendbfchar\n\
                endcmap\nCMapName currentdict /CMap defineresource pop\nend\nend\n";
    let mut bytes = format!("<< {entries} /Length {} >>\nstream\n", data.len()).into_bytes();
    bytes.extend_from_slice(data.as_bytes());
    bytes.extend_from_slice(b"\nendstream");
    bytes
}

/// A `/ToUnicode` whose `/UseCMap` is itself: read once, its code mapped once, and logged as the
/// cycle it is rather than as past a bound.
#[test]
fn a_to_unicode_building_on_itself_is_read_once_and_named_a_cycle() {
    let document = document(&[
        b"<< /Type /Font /Subtype /Type1 /BaseFont /F /ToUnicode 2 0 R >>".to_vec(),
        to_unicode_stream("/UseCMap 2 0 R"),
    ]);
    let dict = document
        .get(ObjectId::new(1, 0))
        .as_dict()
        .cloned()
        .expect("the font is a dictionary");
    let map = pdf_font::to_unicode(&document, &dict);
    assert_eq!(map.char_for(0x41_u32), Some('A'));
    assert_eq!(map.mappings().count(), 1, "one map, not five copies of it");
    let names: Vec<_> = document
        .repairs()
        .iter()
        .map(|repair| repair.class.name)
        .collect();
    assert!(
        names.contains(&"font/to-unicode-use-cmap-cycle"),
        "{names:?}"
    );
    assert!(
        !names.contains(&"font/to-unicode-past-a-bound"),
        "{names:?}"
    );
    assert_eq!(document.cuts(), Vec::new());
}

/// A chain six long, none naming itself, is a depth cut at the fifth map, on the channel.
#[test]
fn a_to_unicode_chain_past_the_depth_is_a_cut() {
    let mut bodies =
        vec![b"<< /Type /Font /Subtype /Type1 /BaseFont /F /ToUnicode 2 0 R >>".to_vec()];
    for number in 2_u32..=7 {
        let next = number.saturating_add(1);
        bodies.push(if number < 7 {
            to_unicode_stream(&format!("/UseCMap {next} 0 R"))
        } else {
            to_unicode_stream("")
        });
    }
    let document = document(&bodies);
    let dict = document
        .get(ObjectId::new(1, 0))
        .as_dict()
        .cloned()
        .expect("the font is a dictionary");
    let map = pdf_font::to_unicode(&document, &dict);
    assert_eq!(map.char_for(0x41_u32), Some('A'));
    let cuts: Vec<_> = document
        .cuts()
        .iter()
        .map(|cut| (cut.bound.name, cut.spent, cut.limit))
        .collect();
    assert_eq!(cuts, [("font/cmap-chain-depth", 6, 5)]);
}
