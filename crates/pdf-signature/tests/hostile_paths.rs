//! RFC 5280 section 6.1's path search over certificates a stranger chose (review 2499's G01).
//!
//! The standard states no bound on building a prospective path, so every bound here is this
//! program's ([`trust::MAX_STEPS`], [`trust::MAX_CANDIDATES`], [`trust::MAX_PATH_LENGTH`]), and
//! what the suite holds is that the search obeys them whatever the certificates say.

#[path = "../src/x509_built.rs"]
mod certificates;

use std::sync::mpsc;
use std::time::Duration;

use pdf_signature::revocation::Material;
use pdf_signature::trust::{self, Trust, TrustAnchor, TrustAnchors};
use pdf_signature::x509::{self, Instant};

/// How long a search that obeys its bounds may take on a loaded machine. The search this guards
/// against visits about 4.4 × 10^12 nodes, so any figure a test can wait for separates the two.
const PATIENCE: Duration = Duration::from_secs(20);

/// 2023-06-01, inside every built certificate's validity.
const AT: Instant = Instant::from_unix_seconds(1_685_577_600);

/// Sixty-four distinct certificates that each name `X` as both subject and issuer, a target that
/// `X` issued, and one anchor named `Y`: no prospective path can ever reach an anchor, and before
/// every node was charged the search visited each ordered selection of up to seven of them.
#[test]
fn a_search_that_meets_no_anchor_is_bounded_by_its_steps() {
    let handle = std::thread::spawn(|| {
        let target = certificates::certificate(&[0x01], "X", "target", &[]);
        let issuers: Vec<Vec<u8>> = (0..64u8)
            .map(|serial| certificates::certificate(&[0x10, serial], "X", "X", &[]))
            .collect();
        let anchor = certificates::certificate(&[0x02], "Y", "Y", &[]);
        let target = x509::parse(&target).expect("the target parses");
        let others: Vec<x509::Certificate<'_>> = issuers
            .iter()
            .map(|der| x509::parse(der).expect("each issuer parses"))
            .collect();
        let anchor = x509::parse(&anchor).expect("the anchor parses");
        let mut anchors = TrustAnchors::none();
        anchors.push(TrustAnchor::of(&anchor));
        let material = Material::read(&[], &[]);
        trust::validate(&target, &others, &anchors, &material, AT)
    });
    let (sender, receiver) = mpsc::channel();
    std::thread::spawn(move || {
        let _ = sender.send(handle.join());
    });
    let answer = receiver
        .recv_timeout(PATIENCE)
        .expect("the search ends within its bound")
        .expect("the search does not panic");
    let Trust::NoPathToAnyAnchor { examined } = answer else {
        panic!("no anchor is named X, so there is no path: {answer:?}");
    };
    assert!(
        examined <= trust::MAX_STEPS,
        "{examined} certificates examined, past the bound of {}",
        trust::MAX_STEPS
    );
}
