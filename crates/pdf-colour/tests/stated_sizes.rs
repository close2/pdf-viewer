//! A size a header or a program states is checked before room for it is held: an ICC table's
//! against its tag (review 2495, L07; ADR 5809), a Type 4 program's instruction count at every
//! instruction (review 2495, L05; ADR 5810).
//!
//! A binary of its own, because it counts what is held live through the test-support allocator,
//! and its tests take [`SERIAL`] so that one test's allocations are not counted as another's.

#[path = "../../../tools/conformance/test-support/counting_allocator.rs"]
mod counting_allocator;

use std::sync::Mutex;

use pdf_colour::function::Function;
use pdf_colour::icc::Profile;
use pdf_syntax::{Document, Object, ObjectId};

/// Held by each test for its count.
static SERIAL: Mutex<()> = Mutex::new(());

/// The most bytes `work` holds live at once.
fn peak_of<T>(work: impl FnOnce() -> T) -> (T, usize) {
    counting_allocator::count_from_here(usize::MAX);
    let answer = work();
    (answer, counting_allocator::peak().unwrap_or(usize::MAX))
}

/// A CMYK profile over an XYZ connection space whose one tag, `A2B0`, is an `mft2` stating 4
/// inputs, 45 grid points and 1 output, with its input curves and no samples.
fn short_lut16_profile() -> Vec<u8> {
    let mut tag = b"mft2\0\0\0\0".to_vec();
    tag.extend_from_slice(&[4, 1, 45, 0]);
    // The identity matrix, in s15Fixed16.
    for index in 0..9 {
        let one: u32 = if index % 4 == 0 { 0x0001_0000 } else { 0 };
        tag.extend_from_slice(&one.to_be_bytes());
    }
    // Two input entries and two output entries per channel.
    tag.extend_from_slice(&2u16.to_be_bytes());
    tag.extend_from_slice(&2u16.to_be_bytes());
    for _ in 0..4 {
        tag.extend_from_slice(&[0, 0, 0xff, 0xff]);
    }
    let mut profile = vec![0u8; 128];
    profile[8] = 2;
    profile[16..20].copy_from_slice(b"CMYK");
    profile[20..24].copy_from_slice(b"XYZ ");
    profile[36..40].copy_from_slice(b"acsp");
    profile.extend_from_slice(&1u32.to_be_bytes());
    profile.extend_from_slice(b"A2B0");
    profile.extend_from_slice(&144u32.to_be_bytes());
    profile.extend_from_slice(&u32::try_from(tag.len()).unwrap_or(0).to_be_bytes());
    profile.extend_from_slice(&tag);
    profile
}

/// **A profile of about two hundred bytes stating a 45^4-sample lookup table reserves no room for
/// it before its first read fails.** The table's samples would be 16 MiB of `f32`; the profile is
/// refused holding less than a mebibyte.
#[test]
fn a_short_table_reserves_nothing_its_tag_does_not_hold() {
    let _serial = SERIAL
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let profile = short_lut16_profile();
    let (parsed, largest) = peak_of(|| Profile::parse(&profile));
    assert!(parsed.is_none(), "the table's samples are missing");
    assert!(
        largest < 1 << 20,
        "{largest} bytes reserved for a table the tag does not hold"
    );
}

/// **A Type 4 program past the instruction bound is refused at the first instruction past it,
/// holding no more than the bound's instructions.** The program is a mebibyte of `1 `, the most
/// [`Function::parse`] decodes, which is half a million instructions; the bound is 2^16, and the
/// program's text is not copied to tokenise it.
#[test]
fn a_program_past_the_instruction_bound_holds_no_more_than_the_bound() {
    let _serial = SERIAL
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let length = 1 << 20;
    let mut bytes = format!(
        "%PDF-1.7\n1 0 obj\n<< /FunctionType 4 /Domain [0 1] /Range [0 1] /Length {length} \
         >>\nstream\n"
    )
    .into_bytes();
    bytes.extend(b"1 ".iter().copied().cycle().take(length));
    bytes.extend_from_slice(b"\nendstream\nendobj\ntrailer\n<< /Size 2 >>\n");
    let Ok(document) = Document::open(bytes) else {
        panic!("a document with a program in it");
    };
    let program = Object::Reference(ObjectId::new(1, 0));
    let (parsed, largest) = peak_of(|| Function::parse(&document, &program));
    assert!(parsed.is_err(), "the program is past the bound");
    assert!(
        largest <= 3 << 20,
        "{largest} bytes held compiling a program refused at 2^16 instructions"
    );
}
