//! The inflater every `FlateDecode` stream goes through is sound when it is
//! dropped (ISO 32000-2 §7.4.4; review 2364 finding D01, ADR 4019).
//!
//! `flate2`'s `zlib-rs` backend holds a `zlib_rs::Inflate` inside its
//! `Decompress`, and the filter holds a `Decompress` for exactly one stream
//! and then drops it. zlib-rs releases before 0.6.9 freed the inflate state
//! through a reference that dropping by value had protected (upstream PR 555),
//! which is undefined behaviour whatever the bytes were. Ordinary execution
//! cannot see that; Miri can, so this test is meant to be run under it as well:
//!
//! ```text
//! cargo +nightly miri test -p pdf-syntax --test flate_drop_soundness
//! ```
//!
//! It fails under Miri with a protector violation on zlib-rs 0.6.6 and passes
//! on the release the lockfile names now.

use flate2::{Decompress, FlushDecompress, Status};

/// A zlib stream (RFC 1950) carrying one stored deflate block (RFC 1951
/// section 3.2.4) of `hello`: header `78 01`, block header `01` (final, stored),
/// `LEN` 5 and its complement, the five bytes, and their Adler-32.
const STORED_HELLO: [u8; 16] = [
    0x78, 0x01, 0x01, 0x05, 0x00, 0xfa, 0xff, b'h', b'e', b'l', b'l', b'o', 0x06, 0x2c, 0x02, 0x15,
];

/// The shape the reported reproducer found in `flate2`: the inflater held
/// in a struct field, the struct then dropped by value.
struct Holder {
    inflater: Decompress,
}

#[test]
fn an_inflater_held_in_a_struct_is_dropped_soundly() {
    let mut holder = Holder {
        inflater: Decompress::new(true),
    };
    let mut output = Vec::with_capacity(16);
    let status = holder
        .inflater
        .decompress_vec(&STORED_HELLO, &mut output, FlushDecompress::Finish)
        .expect("a well-formed stored block inflates");
    assert_eq!(status, Status::StreamEnd);
    assert_eq!(output, b"hello");
    drop(holder);
}

#[test]
fn an_inflater_dropped_by_value_before_any_input_is_sound() {
    let inflater = Decompress::new(true);
    drop(inflater);
}
