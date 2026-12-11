//! A stream frame that does not read, and a stream frame the contract does not allow, refuse with a
//! typed [`Malformed`] whose variant says what kind of refusal it is and whose `Display` is the
//! sentence the refusal has always said (audit finding 2315-E12, ADR 6477). Each test names the
//! exact variant and value, so that a refusal moved to another kind, or a sentence reworded, fails
//! here.

use std::num::NonZeroU32;
use std::time::Duration;

use confined_transport::ring::{MAX_SLOTS, SHAPE_LEN, Shape};
use confined_transport::stream::{
    Budget, Carriage, END, ITEM, ITEM_HEADER_LEN, MAX_CLOSING, Malformed, OPEN_HEADER_LEN,
    Reception, StreamError, decode_credit, decode_end, decode_item, decode_open,
    encode_item_header, encode_slot,
};

/// A budget no test here reaches, so that every refusal below is the frame's own.
const ROOMY: Budget = Budget {
    frames: 64,
    bytes: 1 << 20,
    wall: Duration::from_secs(60),
};

fn credit(items: u32) -> NonZeroU32 {
    NonZeroU32::new(items).unwrap_or(NonZeroU32::MIN)
}

/// An inline item's payload: its header, then `body`.
fn inline(sequence: u32, body: &[u8]) -> Vec<u8> {
    let mut payload = encode_item_header(sequence, Carriage::Inline).to_vec();
    payload.extend_from_slice(body);
    payload
}

/// A slot item's payload: its header, then the slot and the length.
fn in_slot(sequence: u32, slot: u32, length: u32) -> Vec<u8> {
    let mut payload = encode_item_header(sequence, Carriage::Slot).to_vec();
    payload.extend_from_slice(&encode_slot(slot, length));
    payload
}

/// An open request shorter than its header is cut short, whatever the asking protocol's request.
#[test]
fn an_open_request_shorter_than_its_header_is_truncated() {
    assert_eq!(
        decode_open(&[1, 0]),
        Err(Malformed::Truncated(format!(
            "an open request of 2 bytes, shorter than its {OPEN_HEADER_LEN}-byte header"
        )))
    );
}

/// A grant is four bytes; three is a length the layout does not give, and a grant of nothing is
/// below the one item a grant is at least.
#[test]
fn a_grant_of_the_wrong_length_or_of_nothing_is_refused_by_kind() {
    assert_eq!(
        decode_credit(&[0, 0, 1]),
        Err(Malformed::WrongLength(
            "a grant of 3 bytes, which is 4".to_owned()
        ))
    );
    assert_eq!(
        decode_credit(&[0; 4]),
        Err(Malformed::OutOfRange("a grant of no items".to_owned()))
    );
}

/// An item's header, a slot item's body and an item's carriage each refuse as their own kind.
#[test]
fn an_item_that_does_not_read_is_refused_by_kind() {
    assert_eq!(
        decode_item(&[0, 0, 0]),
        Err(Malformed::Truncated(format!(
            "an item of 3 bytes, shorter than its {ITEM_HEADER_LEN}-byte header"
        )))
    );
    let mut short_slot = encode_item_header(0, Carriage::Slot).to_vec();
    short_slot.extend_from_slice(&[0, 0, 0]);
    assert_eq!(
        decode_item(&short_slot),
        Err(Malformed::WrongLength(
            "a slot item whose body is 3 bytes, which is 8".to_owned()
        ))
    );
    assert_eq!(
        decode_item(&[0, 0, 0, 0, 9]),
        Err(Malformed::UnknownValue(
            "an item of carriage 9, which this build does not read".to_owned()
        ))
    );
}

/// An end with no reason is cut short; a closing past its bound and a reason this build does not
/// know are each their own kind.
#[test]
fn an_end_that_does_not_read_is_refused_by_kind() {
    assert_eq!(
        decode_end(&[]),
        Err(Malformed::Truncated("an end with no reason".to_owned()))
    );
    let long = vec![0; MAX_CLOSING.saturating_add(2)];
    assert_eq!(
        decode_end(&long),
        Err(Malformed::OutOfRange(format!(
            "an end whose closing is {} bytes, past the {MAX_CLOSING} a closing may be",
            MAX_CLOSING.saturating_add(1)
        )))
    );
    assert_eq!(
        decode_end(&[7]),
        Err(Malformed::UnknownValue(
            "an end of reason 7, which this build does not know".to_owned()
        ))
    );
}

/// What the stream's contract does not allow where it came — an item out of sequence or past the
/// credit, a kind a stream does not carry, a stop nobody asked for, anything after the end — is
/// out of turn, however well it reads.
#[test]
fn a_frame_the_contract_does_not_allow_is_out_of_turn() {
    let (mut reception, _) = Reception::new(credit(1), ROOMY).expect("a stream opens");
    assert_eq!(
        reception.accept(ITEM, &inline(1, b"b")),
        Err(Malformed::OutOfTurn(
            "item 1 where item 0 was next".to_owned()
        ))
    );
    assert_eq!(
        reception.accept(1, b"an ordinary reply"),
        Err(Malformed::OutOfTurn(
            "a frame of kind 1 inside a stream".to_owned()
        ))
    );
    assert_eq!(
        reception.refused(END, 1 << 20),
        Err(Malformed::OutOfTurn(format!(
            "a frame of kind {END} and 1048576 bytes inside a stream"
        )))
    );
    assert_eq!(
        reception.accept(END, &[1]),
        Err(Malformed::OutOfTurn(
            "an end giving a stop the host had not sent".to_owned()
        ))
    );
    assert!(reception.accept(ITEM, &inline(0, b"a")).is_ok());
    assert_eq!(
        reception.accept(ITEM, &inline(1, b"b")),
        Err(Malformed::OutOfTurn(
            "an item past the credit granted, after 1 items".to_owned()
        ))
    );
    assert!(reception.accept(END, &[0]).is_ok());
    assert_eq!(
        reception.accept(ITEM, &inline(1, b"b")),
        Err(Malformed::OutOfTurn(format!(
            "a frame of kind {ITEM} after the stream's end"
        )))
    );
}

/// A slot item contradicts the ring when the worker holds none or holds another slot for it, and
/// is past a bound when it is longer than its slot.
#[test]
fn a_slot_item_the_ring_does_not_hold_is_refused_by_kind() {
    let (mut ringless, _) = Reception::new(credit(1), ROOMY).expect("a stream opens");
    assert_eq!(
        ringless.accept(ITEM, &in_slot(0, 0, 1)),
        Err(Malformed::Inconsistent(
            "item 0 in ring slot 0 on a worker that holds no ring".to_owned()
        ))
    );
    let ring = Shape::new(64, 2, u64::MAX).expect("a ring of two slots");
    let (mut held, _) = Reception::with_ring(credit(2), ROOMY, Some(ring)).expect("a stream opens");
    assert_eq!(
        held.accept(ITEM, &in_slot(0, 1, 1)),
        Err(Malformed::Inconsistent(
            "item 0 in ring slot 1, where the worker holds slot 0 for it".to_owned()
        ))
    );
    assert_eq!(
        held.accept(ITEM, &in_slot(0, 0, 65)),
        Err(Malformed::OutOfRange(
            "item 0 of 65 bytes in a ring slot of 64".to_owned()
        ))
    );
}

/// A ring frame of the wrong length, and a shape no ring may have, each refuse as their kind.
#[test]
fn a_ring_frame_that_does_not_read_is_refused_by_kind() {
    assert_eq!(
        Shape::decode(&[0; 7]),
        Err(Malformed::WrongLength(format!(
            "a ring of 7 bytes, which is {SHAPE_LEN}"
        )))
    );
    assert_eq!(
        Shape::decode(&[0, 0, 0, 1, 0, 0, 0, 0]),
        Err(Malformed::OutOfRange(format!(
            "a ring of 0 slots, where one to {MAX_SLOTS} is a ring"
        )))
    );
}

/// The stream's violation carries the kind, and prints its own words before the sentence exactly
/// as it did when it carried the sentence alone.
#[test]
fn a_violation_carries_the_kind_and_says_the_same_sentence() {
    let violation = StreamError::Violation(Malformed::OutOfTurn(
        "item 1 where item 0 was next".to_owned(),
    ));
    assert_eq!(
        violation.to_string(),
        "the confined worker broke the stream's contract and was ended: item 1 where item 0 was \
         next"
    );
    assert!(matches!(
        violation,
        StreamError::Violation(Malformed::OutOfTurn(_))
    ));
}
