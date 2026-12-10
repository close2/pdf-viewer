//! The fixtures the library's tests and `quorra-transform`'s tests that start the program both
//! build from, held once (ADR 5829).

#![expect(
    clippy::expect_used,
    reason = "test fixtures: a fixture that cannot be built must fail loudly"
)]

use pdf_syntax::{Document, Limits};

use crate::shared::{Conforming, paints_in_device_cmyk};

/// The configured press of these tests (`data/icc/PROVENANCE.md`'s last section).
pub(crate) const INKS: &[u8] = include_bytes!("../../../../../data/icc/quorra-assumed-inks.icc");

/// The shipped sRGB profile, a monitor profile over RGB: an ICC profile that is no press.
pub(crate) const SRGB: &[u8] = include_bytes!("../../../../../data/icc/sRGB2014.icc");

/// A part 2 file with no output intent that paints in `DeviceCMYK` alone, so the one intent a
/// conversion adds is a CMYK one (`doc/adr/1153`).
pub(crate) fn cmyk_without_an_intent() -> Vec<u8> {
    Conforming {
        contents: Some(paints_in_device_cmyk()),
        ..Conforming::part_two()
    }
    .build()
}

/// The decoded destination profile of the output's first output intent.
pub(crate) fn destination_profile(output: &[u8]) -> Vec<u8> {
    let document = Document::open_with_limits(output.to_vec(), Limits::DEFAULT).expect("it opens");
    let catalog = document.catalog().expect("a catalog");
    let intents = document.get_key(&catalog, "OutputIntents");
    let first = intents
        .as_array()
        .and_then(|intents| intents.first())
        .map(|intent| document.resolve(intent))
        .and_then(|intent| intent.as_dict().cloned())
        .expect("an output intent");
    let profile = document.get_key(&first, "DestOutputProfile");
    let stream = profile.as_stream().expect("a profile stream");
    document
        .decoded_stream_data(stream)
        .expect("it decodes")
        .to_vec()
}
