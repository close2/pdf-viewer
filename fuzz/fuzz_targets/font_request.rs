//! Fuzzes the font port's request and identity as the unconfined broker decodes them
//! (`pdf_font::provider`, review 2307, S12).
//!
//! **The broker is a parser over bytes a document reached.** A confined worker interpreting a
//! hostile page asks its host for a machine font by writing a description of the face it wants;
//! `decode_styled_request` runs in the broker, which is not confined and then reads a file from
//! this machine's disk for the answer. The description is the only thing that crosses and it
//! carries no path (ADR 3066), so what this protects is the decoder's own bounds. The identity
//! that comes back is the broker's own write, decoded by the worker, and is here for the mirror
//! reason.
//!
//! The input is decoded whole as a styled request, as a request without its style, and as an
//! identity; `open_a_face` is not called, because past the decoder it reads this machine's files.
//! Beyond never panicking — overflow checks stay on in this profile — three properties:
//!
//! - **What decodes once decodes again to the same.**
//! - **What decodes re-encodes to a description that decodes the same**, and to the very bytes it
//!   came from where the flags byte's upper nibble, which no field reads, is clear.
//! - **A decoded request lies inside the bounds its decoder documents**: a weight in Table 120's
//!   `1..=1000`, a width in its nine names `1..=9`, and as many characters as its count states,
//!   which the bytes carry four each — the count is a claim about a slice already in hand and
//!   never the size of a buffer.

#![no_main]
#![expect(
    clippy::expect_used,
    reason = "a fuzz target states its properties by failing: `expect` is how a violated one reaches libFuzzer, and each message names the property"
)]

use libfuzzer_sys::fuzz_target;
use pdf_font::provider::{
    decode_identity, decode_request, decode_styled_request, encode_identity, encode_request,
};

/// Where a description's fixed-width head ends, which `provider::HEAD` states and this checks the
/// decoder against.
const HEAD: usize = 15;

fuzz_target!(|data: &[u8]| {
    if let Some((request, style, wanted, skip)) = decode_styled_request(data) {
        assert!(
            (1..=1000).contains(&style.weight),
            "a weight outside Table 120"
        );
        assert!(
            (1..=9).contains(&style.width),
            "a width outside Table 120's names"
        );
        assert_eq!(
            data.len(),
            HEAD.saturating_add(wanted.len().saturating_mul(4)),
            "the characters are not the bytes the description carried"
        );
        let again = decode_styled_request(data).expect("bytes that decoded once decode again");
        assert_eq!(
            format!("{:?}", (request, style, &wanted, skip)),
            format!("{again:?}"),
            "the same description decoded twice gave two answers"
        );
        let written = encode_request(request, style, &wanted, skip);
        let trip = decode_styled_request(&written).expect("a decoded description re-encodes");
        assert_eq!(
            format!("{:?}", (request, style, &wanted, skip)),
            format!("{trip:?}"),
            "a description changed on its way through the encoder"
        );
        if data.get(2).is_some_and(|flags| flags & 0xF0 == 0) {
            assert_eq!(
                written, data,
                "a description with no stray flag bits re-encodes to itself"
            );
        }
        let (plain_request, plain_wanted, plain_skip) = decode_request(data)
            .expect("a description that decodes with its style decodes without");
        assert_eq!(
            format!("{plain_request:?}"),
            format!("{request:?}"),
            "the unstyled reading disagrees on the request"
        );
        assert_eq!((plain_wanted, plain_skip), (wanted, skip));
    } else {
        assert!(
            decode_request(data).is_none(),
            "a reading without the style accepted what the styled one refused"
        );
    }

    if let Some(name) = decode_identity(data) {
        assert_eq!(
            decode_identity(&encode_identity(&name)),
            Some(name),
            "an identity changed on its way through the encoder"
        );
    }
});
