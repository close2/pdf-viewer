use super::{AccessMethod, access_descriptions, distribution_points};
use crate::x509::{X509Error, fixtures::hex, parse};

/// A self-signed P-256 certificate generated with `openssl req -x509` for this test, whose
/// `cRLDistributionPoints` names two points — an LDAP URI, and an HTTP one — and whose
/// `authorityInfoAccess` names an OCSP responder and two `caIssuers` locations, one HTTP and one
/// LDAP. The expected values are the URIs the configuration wrote, which RFC 5280 sections
/// 4.2.1.13 and 4.2.2.1 place where the reader below finds them.
const LOCATED: &str = "\
    308202b73082025ea00302010202140b2052cbf4f3ee762afbb2389687f0d3d2\
    0e9b6c300a06082a8648ce3d04030230243122302006035504030c197265766f\
    636174696f6e206c6f636174696f6e732074657374301e170d32363132303131\
    33303132365a170d3336313132383133303132365a3024312230200603550403\
    0c197265766f636174696f6e206c6f636174696f6e7320746573743059301306\
    072a8648ce3d020106082a8648ce3d030107034200046ff210025c8415b6336c\
    a136851c4fd013a545e5e091e39dec680650b44bbb1f6eed30ad214e89c94871\
    a6bac7758586a3c46208ad094515fe9befaf1338d548a382016c30820168300c\
    0603551d130101ff04023000300e0603551d0f0101ff04040302078030760603\
    551d1f046f306d3045a043a041863f6c6461703a2f2f6c6461702e6578616d70\
    6c652e746573742f636e3d43413f63657274696669636174655265766f636174\
    696f6e4c6973743b62696e6172793024a022a020861e687474703a2f2f63726c\
    2e6578616d706c652e746573742f63612e63726c3081b006082b060105050701\
    010481a33081a0302e06082b060105050730018622687474703a2f2f6f637370\
    2e6578616d706c652e746573742f726573706f6e646572302d06082b06010505\
    0730028621687474703a2f2f63612e6578616d706c652e746573742f69737375\
    65722e636572303f06082b0601050507300286336c6461703a2f2f6c6461702e\
    6578616d706c652e746573742f636e3d43413f63414365727469666963617465\
    3b62696e617279301d0603551d0e0416041423772cdf752ccbafad30962e352e\
    c10e6eee2449300a06082a8648ce3d040302034700304402200a48b0c845ff65\
    d9066b82ced07d4a73e8eefc746052e5babcc3318a7767ab920220268c6d13a2\
    f709038be73f5a68bd1aa765e0259a54ff46662e033693ce0bfe12";
/// Both extensions are carried by the certificate reader and decoded on asking, in the order
/// the certificate writes them.
#[test]
fn a_certificate_names_its_distribution_points_and_its_access_locations() {
    let bytes = hex(LOCATED);
    let certificate = parse(&bytes).expect("a certificate");
    let extensions = certificate.extensions;
    assert_eq!(
        extensions.unrecognised_critical, None,
        "both are written non-critical, so neither is a refusal"
    );
    let points = distribution_points(
        extensions
            .crl_distribution_points
            .expect("cRLDistributionPoints is carried"),
    )
    .expect("a SEQUENCE OF DistributionPoint");
    let uris: Vec<_> = points.iter().map(|point| point.uris.clone()).collect();
    assert_eq!(
        uris,
        [
            vec!["ldap://ldap.example.test/cn=CA?certificateRevocationList;binary"],
            vec!["http://crl.example.test/ca.crl"],
        ]
    );
    assert!(
        points
            .iter()
            .all(|point| !point.reasons && !point.crl_issuer),
        "neither point narrows the reasons or names another CRL issuer"
    );
    let access = access_descriptions(
        extensions
            .authority_info_access
            .expect("authorityInfoAccess is carried"),
    )
    .expect("an AuthorityInfoAccessSyntax");
    let read: Vec<_> = access
        .iter()
        .map(|entry| (entry.method, entry.uri))
        .collect();
    assert_eq!(
        read,
        [
            (
                AccessMethod::Ocsp,
                Some("http://ocsp.example.test/responder")
            ),
            (
                AccessMethod::CaIssuers,
                Some("http://ca.example.test/issuer.cer")
            ),
            (
                AccessMethod::CaIssuers,
                Some("ldap://ldap.example.test/cn=CA?cACertificate;binary")
            ),
        ]
    );
}

/// `reasons [1]` and `cRLIssuer [2]` are said, and a name that is no URI is not carried.
#[test]
fn a_point_that_narrows_its_reasons_or_names_another_issuer_says_so() {
    // SEQUENCE { SEQUENCE { [0] { [0] { [6] "http://a/" , [4] {} } }, [1] 03 01 00 ... } }
    let uri = b"http://a/";
    let mut full_name = vec![0x86, 9];
    full_name.extend_from_slice(uri);
    full_name.extend_from_slice(&[0xA4, 0x00]);
    let mut point_name = vec![0xA0, u8::try_from(full_name.len()).expect("short")];
    point_name.extend(full_name);
    let mut name = vec![0xA0, u8::try_from(point_name.len()).expect("short")];
    name.extend(point_name);
    let mut fields = name;
    fields.extend_from_slice(&[0x81, 0x02, 0x07, 0x80, 0xA2, 0x02, 0xA4, 0x00]);
    let mut point = vec![0x30, u8::try_from(fields.len()).expect("short")];
    point.extend(fields);
    let mut list = vec![0x30, u8::try_from(point.len()).expect("short")];
    list.extend(point);
    let points = distribution_points(&list).expect("a SEQUENCE OF DistributionPoint");
    assert_eq!(points.len(), 1);
    assert_eq!(points[0].uris, ["http://a/"]);
    assert!(points[0].reasons);
    assert!(points[0].crl_issuer);
}

/// A value that is not the extension's `SEQUENCE OF` is refused by name rather than read as none.
#[test]
fn a_value_that_is_not_a_sequence_of_points_is_refused() {
    assert_eq!(
        distribution_points(&[0x04, 0x00]),
        Err(X509Error::MalformedLocations)
    );
    assert_eq!(
        access_descriptions(&[0x30, 0x02, 0x04, 0x00]),
        Err(X509Error::MalformedLocations)
    );
}
