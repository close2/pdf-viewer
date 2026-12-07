//! ISO 14289-2 section 8.4.5.6's second paragraph: a composite font rendered in vertical writing
//! mode, whose embedded program states vertical metrics, states them consistently with §9.7.4.3's
//! `/DW2` and `/W2` (ADR 4823).
//!
//! The program is the repository's Liberation Sans with `vhea` and `vmtx` appended, built the way
//! `vertical_program_metrics_audit.rs` builds it. The helpers are copied rather than shared because
//! that file is an owner's audit, which a round does not edit.

#![expect(
    clippy::arithmetic_side_effects,
    clippy::expect_used,
    clippy::indexing_slicing,
    reason = "test code reads fixed fields from a checked-in font and complete synthetic fixtures"
)]

use std::io::Write as _;

use pdf_model::pdfua::{Claim, FontRule, Unmet, check};
use pdf_syntax::Document;

const BASE: &[u8] = include_bytes!("../../../data/standard-fonts/LiberationSans-Regular.ttf");
const NUM_GLYPHS: usize = 681; // read from maxp in the included deterministic program
const UNITS_PER_EM: u16 = 2048; // read from head in that program

fn be_u16(bytes: &[u8], at: usize) -> u16 {
    u16::from_be_bytes([bytes[at], bytes[at + 1]])
}

fn be_u32(bytes: &[u8], at: usize) -> u32 {
    u32::from_be_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]])
}

fn put_u16(bytes: &mut [u8], at: usize, value: u16) {
    bytes[at..at + 2].copy_from_slice(&value.to_be_bytes());
}

fn put_i16(bytes: &mut [u8], at: usize, value: i16) {
    bytes[at..at + 2].copy_from_slice(&value.to_be_bytes());
}

fn put_u32(bytes: &mut [u8], at: usize, value: u32) {
    bytes[at..at + 4].copy_from_slice(&value.to_be_bytes());
}

fn padded_checksum(bytes: &[u8]) -> u32 {
    bytes.chunks(4).fold(0u32, |sum, chunk| {
        let mut word = [0u8; 4];
        word[..chunk.len()].copy_from_slice(chunk);
        sum.wrapping_add(u32::from_be_bytes(word))
    })
}

#[expect(
    clippy::too_many_lines,
    reason = "one deterministic sfnt fixture rebuild keeps directory offsets and checksums together"
)]
fn with_vertical_metrics(advance: u16) -> Vec<u8> {
    let count = usize::from(be_u16(BASE, 4));
    let mut tables: Vec<([u8; 4], Vec<u8>)> = Vec::new();
    let mut head_adjustment_at = None;
    let mut glyph_count = None;
    for index in 0..count {
        let record = 12 + index * 16;
        let tag: [u8; 4] = BASE[record..record + 4].try_into().expect("four-byte tag");
        if &tag == b"cmap" {
            continue;
        }
        let offset = usize::try_from(be_u32(BASE, record + 8)).expect("table offset fits usize");
        let length = usize::try_from(be_u32(BASE, record + 12)).expect("table length fits usize");
        let mut bytes = BASE[offset..offset + length].to_vec();
        if &tag == b"head" {
            bytes[8..12].fill(0);
        }
        if &tag == b"maxp" {
            glyph_count = Some(usize::from(be_u16(&bytes, 4)));
        }
        tables.push((tag, bytes));
    }
    let glyph_count = glyph_count.expect("the base font has maxp");
    assert_eq!(glyph_count, NUM_GLYPHS, "the fixture's maxp is stable");
    let original_head = &tables
        .iter()
        .find(|(tag, _)| tag == b"head")
        .expect("head table")
        .1;
    assert_eq!(
        be_u16(original_head, 18),
        UNITS_PER_EM,
        "the fixture's unitsPerEm is stable"
    );

    // OpenType vhea: yMaxExtent = max(tsb + yMax - yMin), not simply max(yMax).
    // https://learn.microsoft.com/en-us/typography/opentype/spec/vhea
    // With zero top side bearings, these extrema follow the existing glyph boxes. This keeps
    // the added vhea/vmtx structurally coherent with the outlines rather than merely parseable.
    let head = &tables
        .iter()
        .find(|(tag, _)| tag == b"head")
        .expect("head table")
        .1;
    let loca_format = i16::from_be_bytes([head[50], head[51]]);
    let loca = &tables
        .iter()
        .find(|(tag, _)| tag == b"loca")
        .expect("loca table")
        .1;
    let glyf = &tables
        .iter()
        .find(|(tag, _)| tag == b"glyf")
        .expect("glyf table")
        .1;
    let location = |glyph: usize| -> usize {
        if loca_format == 0 {
            usize::from(u16::from_be_bytes([loca[glyph * 2], loca[glyph * 2 + 1]]))
                .saturating_mul(2)
        } else {
            usize::try_from(u32::from_be_bytes([
                loca[glyph * 4],
                loca[glyph * 4 + 1],
                loca[glyph * 4 + 2],
                loca[glyph * 4 + 3],
            ]))
            .expect("loca offset fits")
        }
    };
    let glyph_heights: Vec<i16> = (0..glyph_count)
        .map(|glyph| {
            let start = location(glyph);
            let end = location(glyph + 1);
            if end.saturating_sub(start) < 10 {
                0
            } else {
                i16::from_be_bytes([glyf[start + 8], glyf[start + 9]])
                    - i16::from_be_bytes([glyf[start + 4], glyf[start + 5]])
            }
        })
        .collect();
    let max_height = glyph_heights.iter().copied().max().expect("glyphs exist");
    let min_bottom = glyph_heights
        .iter()
        .map(|y| i32::from(advance) - i32::from(*y))
        .min()
        .expect("glyphs exist");
    let min_bottom = i16::try_from(min_bottom).expect("vhea signed metric fits");

    let mut vhea = vec![0u8; 36];
    put_u32(&mut vhea, 0, 0x0001_0000);
    put_i16(
        &mut vhea,
        4,
        i16::try_from(UNITS_PER_EM).expect("unitsPerEm fits i16"),
    );
    put_i16(&mut vhea, 6, -512);
    put_u16(&mut vhea, 10, advance);
    put_u16(&mut vhea, 12, 0); // every top side bearing below is zero
    put_i16(&mut vhea, 14, min_bottom);
    put_i16(&mut vhea, 16, max_height);
    put_i16(&mut vhea, 20, 1); // caretSlopeRun: horizontal caret for vertical text
    put_i16(&mut vhea, 32, 0); // metricDataFormat
    put_u16(
        &mut vhea,
        34,
        u16::try_from(glyph_count).expect("glyph count fits"),
    );
    let mut vmtx = Vec::with_capacity(glyph_count.saturating_mul(4));
    for _ in 0..glyph_count {
        vmtx.extend_from_slice(&advance.to_be_bytes());
        vmtx.extend_from_slice(&0i16.to_be_bytes());
    }
    tables.push((*b"vhea", vhea));
    tables.push((*b"vmtx", vmtx));
    tables.sort_by_key(|(tag, _)| *tag);

    let table_count = u16::try_from(tables.len()).expect("table count fits");
    let mut out = vec![0u8; 12 + tables.len().saturating_mul(16)];
    out[..4].copy_from_slice(&BASE[..4]);
    put_u16(&mut out, 4, table_count);
    let leading = u16::try_from(table_count.leading_zeros()).expect("leading-zero count fits");
    let power = 1u16 << 15u16.saturating_sub(leading);
    put_u16(&mut out, 6, power.saturating_mul(16));
    put_u16(
        &mut out,
        8,
        u16::try_from(power.trailing_zeros()).expect("u16 bit index fits u16"),
    );
    put_u16(
        &mut out,
        10,
        table_count
            .saturating_mul(16)
            .saturating_sub(power.saturating_mul(16)),
    );

    for (index, (tag, bytes)) in tables.iter().enumerate() {
        while !out.len().is_multiple_of(4) {
            out.push(0);
        }
        let offset = u32::try_from(out.len()).expect("sfnt remains small");
        let record = 12 + index * 16;
        out[record..record + 4].copy_from_slice(tag);
        let checksum = if tag == b"head" {
            let mut head = bytes.clone();
            head[8..12].fill(0);
            padded_checksum(&head)
        } else {
            padded_checksum(bytes)
        };
        put_u32(&mut out, record + 4, checksum);
        put_u32(&mut out, record + 8, offset);
        put_u32(
            &mut out,
            record + 12,
            u32::try_from(bytes.len()).expect("table length fits"),
        );
        if tag == b"head" {
            head_adjustment_at = Some(offset.saturating_add(8));
        }
        out.extend_from_slice(bytes);
    }
    let adjustment_at = usize::try_from(head_adjustment_at.expect("head table exists"))
        .expect("head adjustment offset fits");
    let adjustment = 0xB1B0_AFBAu32.wrapping_sub(padded_checksum(&out));
    put_u32(&mut out, adjustment_at, adjustment);
    assert_eq!(padded_checksum(&out), 0xB1B0_AFBA, "valid sfnt checksum");
    out
}

/// ISO 14289-2's Table 1: `pdfuaid:part` 2 and the revision part 2 makes required.
const PART_2: &str = "<x:xmpmeta xmlns:x=\"adobe:ns:meta/\"><rdf:RDF \
xmlns:rdf=\"http://www.w3.org/1999/02/22-rdf-syntax-ns#\"><rdf:Description rdf:about=\"\" \
xmlns:pdfuaid=\"http://www.aiim.org/pdfua/ns/id/\" pdfuaid:part=\"2\" pdfuaid:rev=\"2024\"/>\
</rdf:RDF></x:xmpmeta>";

/// A one-page file claiming part 2 that shows three glyphs of `program` through `encoding`, a
/// `CIDFont` stating `/DW2 [880 -1000]` and no `/W2`.
fn claiming(program: &[u8], encoding: &str) -> Document {
    let content = "BT /F1 24 Tf 40 150 Td <002400250026> Tj ET";
    let bodies: Vec<Vec<u8>> = vec![
        b"<< /Type /Catalog /Pages 2 0 R /Metadata 9 0 R >>".to_vec(),
        b"<< /Type /Pages /Kids [3 0 R] /Count 1 >>".to_vec(),
        b"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 200 200] /Resources << /Font << /F1 5 0 R >> >> /Contents 4 0 R >>".to_vec(),
        format!("<< /Length {} >>\nstream\n{content}\nendstream", content.len()).into_bytes(),
        format!("<< /Type /Font /Subtype /Type0 /BaseFont /LiberationSans /Encoding /{encoding} /DescendantFonts [6 0 R] >>").into_bytes(),
        b"<< /Type /Font /Subtype /CIDFontType2 /BaseFont /LiberationSans /CIDSystemInfo << /Registry (Adobe) /Ordering (Identity) /Supplement 0 >> /FontDescriptor 7 0 R /CIDToGIDMap /Identity /DW2 [880 -1000] >>".to_vec(),
        b"<< /Type /FontDescriptor /FontName /LiberationSans /Flags 4 /FontBBox [-200 -300 1100 1000] /ItalicAngle 0 /Ascent 900 /Descent -200 /CapHeight 700 /StemV 80 /FontFile2 8 0 R >>".to_vec(),
        {
            let mut stream = format!("<< /Length {} /Length1 {} >>\nstream\n", program.len(), program.len()).into_bytes();
            stream.extend_from_slice(program);
            stream.extend_from_slice(b"\nendstream");
            stream
        },
        format!(
            "<< /Type /Metadata /Subtype /XML /Length {} >>\nstream\n{PART_2}\nendstream",
            PART_2.len()
        )
        .into_bytes(),
    ];
    let mut out = b"%PDF-2.0\n".to_vec();
    let mut offsets = Vec::new();
    for (index, body) in bodies.iter().enumerate() {
        offsets.push(out.len());
        out.extend_from_slice(format!("{} 0 obj\n", index + 1).as_bytes());
        out.extend_from_slice(body);
        out.extend_from_slice(b"\nendobj\n");
    }
    let xref = out.len();
    out.extend_from_slice(
        format!("xref\n0 {}\n0000000000 65535 f \n", bodies.len() + 1).as_bytes(),
    );
    for offset in offsets {
        out.extend_from_slice(format!("{offset:010} 00000 n \n").as_bytes());
    }
    let _ = write!(
        out,
        "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n",
        bodies.len() + 1
    );
    Document::open(out).expect("the fixture opens")
}

/// The vertical-metrics breaches part 2's check finds in `document`.
fn vertical_breaches(document: &Document) -> Vec<FontRule> {
    let claim = Claim::of(document).expect("the fixture claims part 2");
    assert_eq!(claim.part_number(), Some(2));
    check(document, &claim)
        .into_iter()
        .filter_map(|unmet| match unmet {
            Unmet::Font {
                rule: rule @ FontRule::VerticalMetrics(_),
                ..
            } => Some(rule),
            _ => None,
        })
        .collect()
}

/// `vmtx` advancing a full em of 2048 units is `/DW2`'s `w1` of -1000 thousandths, and the part
/// is met; an advance of 1536 units is -750, a quarter of an em from what the dictionary states,
/// and the part is unmet for the first code shown.
#[test]
fn a_vertical_font_s_vmtx_agrees_with_its_dw2() {
    let agreeing = with_vertical_metrics(UNITS_PER_EM);
    assert_eq!(vertical_breaches(&claiming(&agreeing, "Identity-V")), []);
    let disagreeing = with_vertical_metrics(1536);
    assert_eq!(
        vertical_breaches(&claiming(&disagreeing, "Identity-V")),
        [FontRule::VerticalMetrics(0x24)]
    );
}

/// The clause's condition is "used for rendering in vertical writing mode": the same program shown
/// through `Identity-H` is horizontal, and its `vmtx` is no statement the sentence compares.
#[test]
fn a_horizontal_font_s_vmtx_is_not_compared() {
    let disagreeing = with_vertical_metrics(1536);
    assert_eq!(vertical_breaches(&claiming(&disagreeing, "Identity-H")), []);
}
