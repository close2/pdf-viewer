//! Font programs built to make a reader hold or do far more than their bytes (review 2492).
//!
//! Each case runs alone in a child under a processor-time and a counted memory bound (review
//! 2498's harness C8, ADR 4325), so that a reader that does not bound what it holds fails one test
//! rather than the machine.

#![allow(
    clippy::expect_used,
    reason = "a fixture that does not build is a broken test, and saying so is the test's answer"
)]

#[path = "../../../tools/conformance/test-support/counting_allocator.rs"]
mod counting_allocator;
#[path = "../../../tools/conformance/test-support/hostile_shapes.rs"]
mod hostile_shapes;

use std::time::Duration;

use pdf_font::cff::{CffError, CodeToGlyph, MAX_GLYPH_NAME_BYTES};

/// The most glyphs a CFF's `CharStrings` INDEX can count (Adobe Technical Note #5176 section 5: an
/// INDEX's count is a `Card16`).
const GLYPHS: u16 = u16::MAX;

/// The first string identifier past the 391 standard strings: the String INDEX's item 0
/// (Technical Note #5176 section 10).
const FIRST_CUSTOM_SID: u16 = 391;

/// A CFF INDEX with four-byte offsets (Technical Note #5176 section 5).
#[expect(
    clippy::arithmetic_side_effects,
    reason = "every fixture is a few hundred kilobytes"
)]
fn index(items: &[Vec<u8>]) -> Vec<u8> {
    let mut out = u16::try_from(items.len())
        .expect("a fixture INDEX counts at most 65 535 items")
        .to_be_bytes()
        .to_vec();
    if items.is_empty() {
        return out;
    }
    out.push(4);
    let mut offset = 1u32;
    out.extend_from_slice(&offset.to_be_bytes());
    for item in items {
        offset += u32::try_from(item.len()).expect("a fixture item is small");
        out.extend_from_slice(&offset.to_be_bytes());
    }
    for item in items {
        out.extend_from_slice(item);
    }
    out
}

/// One DICT entry whose operand is a five-byte integer (Technical Note #5176 Table 3's `29`), so
/// that every Top DICT the fixture writes is the same length whatever its offsets.
fn entry(operand: usize, operator: u8) -> Vec<u8> {
    let mut out = vec![29];
    out.extend_from_slice(
        &i32::try_from(operand)
            .expect("a fixture is small")
            .to_be_bytes(),
    );
    out.push(operator);
    out
}

/// A bare CFF of [`GLYPHS`] glyphs whose custom charset gives every glyph but `.notdef` the one
/// string `name`, and whose custom encoding gives codes 1 to 255 to glyphs 1 to 255.
///
/// Technical Note #5176 section 13's charset format 0 names a string identifier per glyph, so one
/// identifier for every glyph is two bytes a glyph; section 12's encoding format 0 is a code per
/// glyph from glyph 1.
#[expect(
    clippy::arithmetic_side_effects,
    reason = "the offsets of a fixture of a few hundred kilobytes"
)]
fn one_name_for_every_glyph(name: &[u8]) -> Vec<u8> {
    let header = [1u8, 0, 4, 4];
    let names = index(&[b"F".to_vec()]);
    let strings = index(&[name.to_vec()]);
    let global = index(&[]);
    // The Top DICT INDEX holds one item of three six-byte entries: 2 + 1 + 2 * 4 + 18 bytes.
    let top_dict_index = 2 + 1 + 2 * 4 + 18;
    let charset_at = header.len() + names.len() + top_dict_index + strings.len() + global.len();
    let mut charset = vec![0u8];
    for _ in 1..GLYPHS {
        charset.extend_from_slice(&FIRST_CUSTOM_SID.to_be_bytes());
    }
    let encoding_at = charset_at + charset.len();
    let mut encoding = vec![0u8, 255];
    encoding.extend(1..=255u8);
    let charstrings_at = encoding_at + encoding.len();
    // `endchar`, Type 2 charstring operator 14 (Adobe Technical Note #5177), for every glyph.
    let charstrings = index(&vec![vec![14u8]; usize::from(GLYPHS)]);

    let mut top = entry(charset_at, 15);
    top.extend(entry(encoding_at, 16));
    top.extend(entry(charstrings_at, 17));
    let mut out = header.to_vec();
    out.extend(names);
    out.extend(index(&[top]));
    out.extend(strings);
    out.extend(global);
    assert_eq!(
        out.len(),
        charset_at,
        "the charset's offset is where it is written"
    );
    out.extend(charset);
    out.extend(encoding);
    assert_eq!(
        out.len(),
        charstrings_at,
        "the CharStrings' offset is where they are written"
    );
    out.extend(charstrings);
    out
}

/// 2492-U03: 65 534 glyphs share one name of [`MAX_GLYPH_NAME_BYTES`], and the name is held once.
///
/// A charset gives each glyph a string identifier (Technical Note #5176 section 13), and nothing
/// stops it giving one identifier to every glyph. The reader copied the string per glyph, so the
/// program's bytes were multiplied by its glyph count: 64 MiB of names here, and 64 GiB for a
/// string of a mebibyte. A name is shared by every glyph and code that answers it now, so what
/// the reader holds is a few bytes a glyph beside the program (ADR 5653).
#[test]
fn a_name_every_glyph_shares_is_held_once() {
    let bounds = hostile_shapes::Bounds::new(Duration::from_secs(30), 16 << 20).counted_by(
        counting_allocator::count_from_here,
        counting_allocator::peak,
    );
    let outcome = hostile_shapes::in_a_child(bounds, || {
        let program = one_name_for_every_glyph(&[b'a'; MAX_GLYPH_NAME_BYTES]);
        let Ok(CodeToGlyph::Named(named)) = CodeToGlyph::read(&program) else {
            panic!("a name at the bound is admitted");
        };
        let name = "a".repeat(MAX_GLYPH_NAME_BYTES);
        assert_eq!(
            named.by_name.get(name.as_str()),
            Some(&1),
            "the name resolves to the lowest glyph that has it"
        );
        assert_eq!(
            named.builtin_names[255].as_deref(),
            Some(name.as_str()),
            "the built-in encoding's codes are named by the charset"
        );
    });
    println!(
        "U03, one name for every glyph: peak {:?} bytes, {:?}",
        outcome.peak, outcome.processor
    );
    outcome.assert_within_bounds();
}

/// 2492-U03: a glyph name one byte past [`MAX_GLYPH_NAME_BYTES`] refuses the program by name.
#[test]
fn a_name_past_the_bound_refuses_the_program_by_name() {
    let program = one_name_for_every_glyph(&[b'a'; MAX_GLYPH_NAME_BYTES + 1]);
    assert!(
        matches!(
            CodeToGlyph::read(&program),
            Err(CffError::GlyphNameTooLong { glyph: 1, bytes }) if bytes == MAX_GLYPH_NAME_BYTES + 1
        ),
        "the first glyph to carry it is named"
    );
}

/// A CID-keyed bare CFF of two glyphs whose `FDArray` holds [`GLYPHS`] Font DICTs, each naming a
/// Private DICT whose `Subrs` locates one Local Subr INDEX of [`GLYPHS`] empty items.
///
/// Where `one_private`, every Font DICT names the same Private DICT; otherwise each names its own,
/// and every one of those locates the same INDEX (Technical Note #5176 Table 23's `Subrs` is an
/// offset from the Private DICT's own start, so different DICTs may land on one INDEX).
#[expect(
    clippy::arithmetic_side_effects,
    reason = "the offsets of a fixture of about a mebibyte"
)]
fn font_dicts_over_one_subr_index(one_private: bool) -> Vec<u8> {
    const PRIVATE: usize = 6;
    let header = [1u8, 0, 4, 4];
    let names = index(&[b"F".to_vec()]);
    let strings = index(&[b"Adobe".to_vec(), b"Identity".to_vec()]);
    let global = index(&[]);
    // ROS (three operands and `12 30`), charset, CharStrings, FDArray and FDSelect.
    let top_len = 3 * 5 + 2 + 6 + 6 + 7 + 7;
    let top_dict_index = 2 + 1 + 2 * 4 + top_len;
    let charset_at = header.len() + names.len() + top_dict_index + strings.len() + global.len();
    // Technical Note #5176 section 13's format 2: glyph 1 is CID 1.
    let charset = [2u8, 0, 1, 0, 0];
    let fd_select_at = charset_at + charset.len();
    // Section 19's format 3: one range, every glyph under Font DICT 0.
    let fd_select = [3u8, 0, 1, 0, 0, 0, 0, 2];
    let charstrings_at = fd_select_at + fd_select.len();
    let charstrings = index(&[vec![14u8], vec![14u8]]);
    let privates_at = charstrings_at + charstrings.len();
    let private_count = if one_private { 1 } else { usize::from(GLYPHS) };
    let subrs_at = privates_at + PRIVATE * private_count;
    let mut privates = Vec::new();
    for private in 0..private_count {
        privates.extend(entry(subrs_at - (privates_at + PRIVATE * private), 19));
    }
    // A Card16 count, a one-byte offset size and 65 536 offsets of 1: every item empty.
    let mut subrs = GLYPHS.to_be_bytes().to_vec();
    subrs.push(1);
    subrs.extend(std::iter::repeat_n(1u8, usize::from(GLYPHS) + 1));
    let fd_array_at = subrs_at + subrs.len();
    let font_dicts: Vec<Vec<u8>> = (0..usize::from(GLYPHS))
        .map(|dict| {
            let at = if one_private {
                privates_at
            } else {
                privates_at + PRIVATE * dict
            };
            let mut private = vec![29];
            private.extend_from_slice(&i32::try_from(PRIVATE).expect("small").to_be_bytes());
            private.extend(entry(at, 18));
            private
        })
        .collect();

    let mut top = entry(usize::from(FIRST_CUSTOM_SID), 29)[..5].to_vec();
    top.extend(&entry(usize::from(FIRST_CUSTOM_SID) + 1, 29)[..5]);
    top.extend(&entry(0, 29)[..5]);
    top.extend([12, 30]);
    top.extend(entry(charset_at, 15));
    top.extend(entry(charstrings_at, 17));
    top.extend(&entry(fd_array_at, 0)[..5]);
    top.extend([12, 36]);
    top.extend(&entry(fd_select_at, 0)[..5]);
    top.extend([12, 37]);
    assert_eq!(
        top.len(),
        top_len,
        "the Top DICT is the length its offsets assumed"
    );
    let mut out = header.to_vec();
    out.extend(names);
    out.extend(index(&[top]));
    out.extend(strings);
    out.extend(global);
    assert_eq!(
        out.len(),
        charset_at,
        "the charset's offset is where it is written"
    );
    out.extend(charset);
    out.extend(fd_select);
    out.extend(charstrings);
    out.extend(privates);
    assert_eq!(
        out.len(),
        subrs_at,
        "the Subr INDEX's offset is where it is written"
    );
    out.extend(subrs);
    out.extend(index(&font_dicts));
    out
}

/// The bounds a U04 case runs under: 64 MiB and thirty seconds, where reading every Font DICT's
/// Subr INDEX again was 65 535 × 65 535 slices, about 64 GiB.
fn writers_bounds() -> hostile_shapes::Bounds {
    hostile_shapes::Bounds::new(Duration::from_secs(30), 64 << 20).counted_by(
        counting_allocator::count_from_here,
        counting_allocator::peak,
    )
}

/// 2492-U04: the subsetter's reader takes 65 535 Font DICTs over one Private DICT apart once.
///
/// Every Font DICT names one Private DICT, whose Subr INDEX holds 65 535 items (Technical Note
/// #5176 sections 18 and 19). The reader read that Private DICT and its INDEX again for each Font
/// DICT: the product of the two counts. Each is read once now, by where it is (ADR 5654). The
/// program is CID-keyed, which the compact subsetter refuses after taking it apart.
#[test]
fn the_subsetters_reader_reads_a_shared_private_dict_once() {
    let outcome = hostile_shapes::in_a_child(writers_bounds(), || {
        let program = font_dicts_over_one_subr_index(true);
        let subset = pdf_font::embed::compact_subset(&program, &[1].into());
        assert!(subset.is_err(), "a CID-keyed program names no glyph to it");
    });
    println!(
        "U04, one Private DICT: peak {:?} bytes, {:?}",
        outcome.peak, outcome.processor
    );
    outcome.assert_within_bounds();
}

/// 2492-U04: 65 535 Private DICTs that locate one Subr INDEX share it in the reader too.
#[test]
fn the_subsetters_reader_reads_a_shared_subr_index_once() {
    let outcome = hostile_shapes::in_a_child(writers_bounds(), || {
        let program = font_dicts_over_one_subr_index(false);
        let subset = pdf_font::embed::compact_subset(&program, &[1].into());
        assert!(subset.is_err(), "a CID-keyed program names no glyph to it");
    });
    println!(
        "U04, one Subr INDEX: peak {:?} bytes, {:?}",
        outcome.peak, outcome.processor
    );
    outcome.assert_within_bounds();
}

/// 2492-U04 in the advance writer: restating one glyph's advance copies the shared Subr INDEX
/// once, not once per Font DICT (ADR 5654).
#[test]
fn restating_an_advance_copies_a_shared_subr_index_once() {
    let outcome = hostile_shapes::in_a_child(writers_bounds(), || {
        let program = font_dicts_over_one_subr_index(true);
        // Either answer is an answer: the claim is what reaching it held.
        let _restated = pdf_font::cff::with_advances(&program, &[(1, 500)].into());
    });
    println!(
        "U04, the advance writer: peak {:?} bytes, {:?}",
        outcome.peak, outcome.processor
    );
    outcome.assert_within_bounds();
}

/// Adobe Type 1 Font Format section 7.1's encryption under the key `r`.
fn type1_encrypt(plain: &[u8], mut r: u16) -> Vec<u8> {
    plain
        .iter()
        .map(|&byte| {
            let cipher = byte ^ u8::try_from(r >> 8).expect("a u16 shifted by 8 fits a u8");
            r = u16::from(cipher)
                .wrapping_add(r)
                .wrapping_mul(52845)
                .wrapping_add(22719);
            cipher
        })
        .collect()
}

/// How many levels of subroutines each fan-out glyph enters below itself.
const FAN_LEVELS: u8 = 8;
/// How many calls each subroutine but the last makes to the next.
const FAN_OUT: usize = 4;
/// How many glyphs the fan-out program holds besides `.notdef`.
const FAN_GLYPHS: usize = 4096;

/// A Type 1 program (Adobe Type 1 Font Format chapters 2, 6 and 7) of [`FAN_GLYPHS`] glyphs, each
/// `0 500 hsbw 0 callsubr endchar`, where subroutine `k` calls subroutine `k + 1` [`FAN_OUT`]
/// times and the last only returns: each glyph's walk reads about 262 000 operands and operators,
/// a quarter of one glyph's bound, and the program's about 1.07 × 10⁹.
fn fan_out_type1() -> Vec<u8> {
    // Section 6.2's encodings: -107..=107 in one byte, 108..=1131 in two.
    let small = |value: u8| value.checked_add(139).expect("an operand under 108");
    let hsbw = [small(0), 248, 136, 13];
    let stored = |body: &[u8]| {
        let mut plain = vec![0x5a; 4];
        plain.extend_from_slice(body);
        type1_encrypt(&plain, 4330)
    };
    let mut private = format!(
        "dup /Private 8 dict dup begin\n/RD{{string currentfile exch readstring pop}}executeonly def\n\
         /ND{{noaccess def}}executeonly def\n/NP{{noaccess put}}executeonly def\n/lenIV 4 def\n\
         /Subrs {} array\n",
        FAN_LEVELS + 1
    )
    .into_bytes();
    for level in 0..=FAN_LEVELS {
        let mut body = Vec::new();
        if level < FAN_LEVELS {
            for _ in 0..FAN_OUT {
                body.extend_from_slice(&[small(level.saturating_add(1)), 10]);
            }
        }
        body.push(11);
        let body = stored(&body);
        private.extend_from_slice(format!("dup {level} {} RD ", body.len()).as_bytes());
        private.extend_from_slice(&body);
        private.extend_from_slice(b" NP\n");
    }
    private.extend_from_slice(
        format!("2 index /CharStrings {} dict dup begin\n", FAN_GLYPHS + 1).as_bytes(),
    );
    let mut glyph = |name: &str, body: &[u8]| {
        let body = stored(body);
        private.extend_from_slice(format!("/{name} {} RD ", body.len()).as_bytes());
        private.extend_from_slice(&body);
        private.extend_from_slice(b" ND\n");
    };
    glyph(".notdef", &[hsbw.as_slice(), &[14]].concat());
    for index in 0..FAN_GLYPHS {
        glyph(
            &format!("g{index}"),
            &[hsbw.as_slice(), &[small(0), 10, 14]].concat(),
        );
    }
    private
        .extend_from_slice(b"end\nend\nreadonly put\nnoaccess put\nmark currentfile closefile\n");
    let mut plain = b"\xff\xff\xff\xff".to_vec();
    plain.extend_from_slice(&private);
    let mut data = b"%!PS-AdobeFont-1.0: Fanned 001\n/FontName /Fanned def\n\
        /FontMatrix [0.001 0 0 0.001 0 0] readonly def\n/Encoding StandardEncoding def\n\
        currentfile eexec\n"
        .to_vec();
    data.extend_from_slice(&type1_encrypt(&plain, 55665));
    data
}

/// 2492-U10: a Type 1 program whose every glyph fans out through its subroutines is refused by
/// name once its walks spend the one budget a program is given, before any is drawn.
///
/// Each glyph is a quarter of one glyph's bound, so no glyph is refused for itself; the program
/// is about thirty-three times `cff::PROGRAM_OPERATIONS`. Walked, drawn, translated and proved
/// glyph by glyph under the per-glyph bound alone, it is about 4 × 10⁹ operations (ADR 5878).
#[test]
fn a_type1_program_past_its_budget_is_refused_by_name_before_it_is_drawn() {
    let bounds = hostile_shapes::Bounds::new(Duration::from_secs(20), 64 << 20).counted_by(
        counting_allocator::count_from_here,
        counting_allocator::peak,
    );
    let outcome = hostile_shapes::in_a_child(bounds, || {
        let system = pdf_font::embed::SystemInfo {
            registry: b"Adobe".to_vec(),
            ordering: b"Identity".to_vec(),
            supplement: 0,
        };
        let refused = pdf_font::type1::as_cid_keyed_cff(&fan_out_type1(), &system)
            .expect_err("the program passes its budget");
        assert!(
            refused.to_string().contains("32 000 000"),
            "refused by the program's budget: {refused}"
        );
    });
    println!(
        "U10, a fanned-out Type 1 program: peak {:?} bytes, {:?}",
        outcome.peak, outcome.processor
    );
    outcome.assert_within_bounds();
}
