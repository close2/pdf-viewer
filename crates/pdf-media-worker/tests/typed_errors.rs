//! The media worker's decoders refuse with a typed error whose variant says what kind of refusal it
//! is and whose `Display` is the sentence the refusal has always said (audit finding 2315-E12,
//! ADR 6447). Each test names the exact variant and value, so that a refusal moved to another kind,
//! or a sentence reworded, fails here.

use pdf_media_worker::aac::{AacError, Session};
use pdf_media_worker::mp4::{self, Mp4Error, OBJECT_TYPE_MPEG4_AUDIO};
use pdf_media_worker::wire::{self, WireError};

/// A box request cut short in the middle of its length is a truncation, and the literal says which
/// field.
#[test]
fn a_box_request_cut_short_is_truncated() {
    assert_eq!(
        wire::decode_box_request(&[wire::VERSION, 1, 2, 3]),
        Err(WireError::Truncated(
            "a box request cut short before its length"
        ))
    );
}

/// A message of a version this side does not read is a version refusal, with the sentence naming
/// both versions.
#[test]
fn a_message_of_another_version_is_a_version_refusal() {
    let other = wire::VERSION.wrapping_add(1);
    assert_eq!(
        wire::decode_box_request(&[other]),
        Err(WireError::Version(format!(
            "a box request of version {other}, and this side reads version {}",
            wire::VERSION
        )))
    );
}

/// A box header longer than the reader's bound is a bound refusal.
#[test]
fn a_box_header_past_the_bound_is_past_a_bound() {
    let mut payload = vec![wire::VERSION];
    payload.extend_from_slice(&[0; 16]);
    payload.extend_from_slice(&[0; mp4::TOP_HEADER_BYTES + 1]);
    assert_eq!(
        wire::decode_box_request(&payload),
        Err(WireError::PastABound(
            "a box header of 33 bytes, past the 32 one is read from".to_owned()
        ))
    );
}

/// A header cut short is a truncation, and a box larger than the file is misplaced.
#[test]
fn a_top_level_box_is_truncated_or_misplaced() {
    assert_eq!(
        mp4::top_level_box(&[0, 0], 0, 1_000),
        Err(Mp4Error::Truncated {
            what: "a box header"
        })
    );
    let mut header = 2_000_u32.to_be_bytes().to_vec();
    header.extend_from_slice(b"free");
    assert_eq!(
        mp4::top_level_box(&header, 0, 1_000),
        Err(Mp4Error::Misplaced(
            "a free box of 2000 bytes at 0, where 1000 remain".to_owned()
        ))
    );
}

/// A track of another object type, and a track with no configuration, each refuse with their own
/// variant.
#[test]
fn an_aac_session_refuses_by_kind() {
    assert_eq!(
        Session::new(0x6B, &[1]).err(),
        Some(AacError::ObjectType(0x6B))
    );
    assert_eq!(
        Session::new(OBJECT_TYPE_MPEG4_AUDIO, &[]).err(),
        Some(AacError::NoConfiguration)
    );
}
