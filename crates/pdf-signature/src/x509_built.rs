//! Certificates built in the test, for suites that need many of them and none that verifies.
//!
//! RFC 5280 section 4.1's structure, encoded by hand: a version 3 `tbsCertificate` naming an
//! issuer and a subject by one common name each, over a small RSA key, with an optional private
//! extension that pads the `tbsCertificate` to a chosen length. The signature is three octets
//! that verify under nothing, which is all a suite about a bound needs: the walks it exercises
//! compare names and bytes and never reach a key.

/// One DER value: a tag, a definite length in X.690 clause 8.1.3's short or long form, and the
/// contents.
pub(crate) fn tlv(tag: u8, contents: &[u8]) -> Vec<u8> {
    let mut out = vec![tag];
    match u8::try_from(contents.len()) {
        Ok(short) if short < 0x80 => out.push(short),
        _ => {
            let length = contents.len().to_be_bytes();
            let significant: Vec<u8> = length
                .iter()
                .copied()
                .skip_while(|&octet| octet == 0)
                .collect();
            // A `usize` has at most eight octets, so the count is far below the octet's range.
            let count = significant
                .iter()
                .fold(0u8, |count, _| count.saturating_add(1));
            out.push(0x80 | count);
            out.extend_from_slice(&significant);
        }
    }
    out.extend_from_slice(contents);
    out
}

/// RFC 5280 section 4.1.2.4's `Name`, one RDN of one `commonName` (2.5.4.3).
pub(crate) fn name(common_name: &str) -> Vec<u8> {
    let attribute = tlv(
        0x30,
        &[
            tlv(0x06, &[0x55, 0x04, 0x03]),
            tlv(0x0C, common_name.as_bytes()),
        ]
        .concat(),
    );
    tlv(0x30, &tlv(0x31, &attribute))
}

/// A certificate with `serial`, issued by `issuer` to `subject`, whose `tbsCertificate` carries
/// `padding` in a non-critical extension of a private arc (none where it is empty).
pub(crate) fn certificate(serial: &[u8], issuer: &str, subject: &str, padding: &[u8]) -> Vec<u8> {
    // sha256WithRSAEncryption, RFC 4055 section 5, with RFC 8017's NULL parameters.
    let algorithm = tlv(
        0x30,
        &[
            tlv(
                0x06,
                &[0x2A, 0x86, 0x48, 0x86, 0xF7, 0x0D, 0x01, 0x01, 0x0B],
            ),
            vec![0x05, 0x00],
        ]
        .concat(),
    );
    let validity = tlv(
        0x30,
        &[tlv(0x17, b"250101000000Z"), tlv(0x17, b"350101000000Z")].concat(),
    );
    let rsa_encryption = tlv(
        0x30,
        &[
            tlv(
                0x06,
                &[0x2A, 0x86, 0x48, 0x86, 0xF7, 0x0D, 0x01, 0x01, 0x01],
            ),
            vec![0x05, 0x00],
        ]
        .concat(),
    );
    let key = tlv(
        0x30,
        &[
            tlv(0x02, &[0x00, 0xC1, 0x07, 0x05]),
            tlv(0x02, &[0x01, 0x00, 0x01]),
        ]
        .concat(),
    );
    let spki = tlv(
        0x30,
        &[rsa_encryption, tlv(0x03, &[&[0x00][..], &key].concat())].concat(),
    );
    let mut tbs = [
        tlv(0xA0, &tlv(0x02, &[0x02])),
        tlv(0x02, serial),
        algorithm.clone(),
        name(issuer),
        validity,
        name(subject),
        spki,
    ]
    .concat();
    if !padding.is_empty() {
        // 1.3.6.1.4.1.99999.1, an arc no reader recognises, so the extension is skipped.
        let extension = tlv(
            0x30,
            &[
                tlv(
                    0x06,
                    &[0x2B, 0x06, 0x01, 0x04, 0x01, 0x86, 0x8D, 0x1F, 0x01],
                ),
                tlv(0x04, padding),
            ]
            .concat(),
        );
        tbs.extend(tlv(0xA3, &tlv(0x30, &extension)));
    }
    tlv(
        0x30,
        &[tlv(0x30, &tbs), algorithm, tlv(0x03, &[0x00, 0x01, 0x02])].concat(),
    )
}
