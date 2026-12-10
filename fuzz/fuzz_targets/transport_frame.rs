//! Fuzzes `confined_transport::frame`'s header, the first thing a host reads of every byte a
//! confined worker writes (review 2307, S12).
//!
//! **The header is the one parser every protocol shares.** `pdf-sandbox`, `viewer-confined`,
//! `pdf-vfs`, the script worker and the media worker all cross this transport, and each host reads
//! a worker's nine bytes with `frame::parse_header` before it allocates anything from the length
//! they state. A header the worker chose that this accepts wrongly is a buffer the host sizes from
//! a claim.
//!
//! The input is read as a run of frames, as the host's `next_header` reads a worker's pipe: nine
//! bytes of header, then as many payload bytes as the header says, over and over, until the bytes
//! end. Beyond never panicking — overflow checks stay on in this profile — three properties:
//!
//! - **A header is accepted exactly when its length is within `MAX_MESSAGE`**, and the kind comes
//!   back untouched, whatever it is.
//! - **A header the encoder wrote reads back the same**: `header(kind, length)` then `parse_header`
//!   is the pair it was made from.
//! - **A walk over the frames consumes every byte exactly once**: each step takes the header and
//!   the payload the header claims and no more, so that no length the walk believes takes it
//!   outside the input; a frame claiming more than the input holds ends the walk, as the host's
//!   `read_exactly` ends on a closed pipe.
//!
//! **What this does not reach**: the host's interleaving of resource requests, notices and answers
//! (`Host::next_header`) is bound to a live child process and its operating-system pipes, so a
//! target cannot drive it from bytes without a process to read them; this target reaches the
//! header parse it begins with and the frame walk's arithmetic, and the stream layer above is
//! `confined_stream`'s.

#![no_main]
#![expect(
    clippy::expect_used,
    reason = "a fuzz target states its properties by failing: `expect` is how a violated one reaches libFuzzer, and each message names the property"
)]

use confined_transport::frame::{HEADER_LEN, MAX_MESSAGE, header, parse_header};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let mut rest = data;
    let mut walked = 0_usize;
    while let Some((head, after)) = rest.split_first_chunk::<HEADER_LEN>() {
        let parsed = parse_header(*head);
        let claimed =
            u64::from_be_bytes(head[1..].try_into().expect("eight bytes follow the kind"));
        assert_eq!(
            parsed.is_some(),
            claimed <= MAX_MESSAGE,
            "a header is accepted exactly when its length is within the bound"
        );
        assert_eq!(
            parsed,
            parse_header(*head),
            "a header read twice read differently"
        );
        let Some((kind, length)) = parsed else {
            return;
        };
        assert_eq!(kind, head[0], "the kind comes back untouched");
        assert_eq!(length as u64, claimed, "the length comes back untouched");
        assert_eq!(
            parse_header(header(kind, length)),
            Some((kind, length)),
            "a header changed on its way through the encoder"
        );
        // A payload past the input ends the walk, as a closed pipe ends the host's read.
        let Some(payload_end) = after.get(..length).map(<[u8]>::len) else {
            return;
        };
        walked = walked
            .saturating_add(HEADER_LEN)
            .saturating_add(payload_end);
        rest = &after[payload_end..];
        assert_eq!(
            walked.saturating_add(rest.len()),
            data.len(),
            "the walk lost or counted a byte twice"
        );
    }
});
