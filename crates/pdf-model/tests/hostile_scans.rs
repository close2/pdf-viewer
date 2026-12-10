//! What a file that states many items of one kind makes a per-item search do, each case run alone
//! in a child process under a processor-time bound (review 2498's harness C8, ADR 4325).
//!
//! Review 2498's R08 gathers them: a `contains`, `position`, `find` or forward scan inside a loop
//! over the same items is quadratic in a count the file states. Each fix is an index or a single
//! pass at its site, and each test below states the count that made the scan visible.

use std::time::Duration;

use pdf_model::page::Pages;
use pdf_syntax::{Document, ObjectId};

use crate::hostile_shapes::{self, Bounds};

/// Ten seconds of processor time: each case opens a file of a few hundred thousand objects, a few
/// seconds, and then makes one pass over its items once indexed.
fn bounds() -> Bounds {
    Bounds::new(Duration::from_secs(10), usize::MAX)
}

/// 2496-B14: a page of 200 000 `Text` annotations, each `/IRT` the one before and each setting a
/// `/Marked` state for a user of its own. §12.5.6.3's walk filtered the whole reply list per node
/// it reached and searched the kept states per state, so a chain of R replies was 2 × R² steps;
/// replies grouped by target and states kept by (user, model) are one pass (ADR 5926).
#[test]
fn a_long_chain_of_replies_is_walked_once() {
    const REPLIES: usize = 200_000;
    let first = 4;
    let annots = (0..=REPLIES)
        .map(|index| format!("{} 0 R", first + index))
        .collect::<Vec<_>>()
        .join(" ");
    let mut objects = vec![
        b"<< /Type /Catalog /Pages 2 0 R >>".to_vec(),
        b"<< /Type /Pages /Kids [3 0 R] /Count 1 >>".to_vec(),
        format!("<< /Type /Page /Parent 2 0 R /MediaBox [0 0 10 10] /Annots [{annots}] >>")
            .into_bytes(),
        b"<< /Type /Annot /Subtype /Text /Rect [0 0 1 1] >>".to_vec(),
    ];
    objects.extend((1..=REPLIES).map(|index| {
        format!(
            "<< /Type /Annot /Subtype /Text /Rect [0 0 1 1] /IRT {} 0 R /T (u{index}) \
             /StateModel (Marked) /State (Marked) >>",
            first + index - 1
        )
        .into_bytes()
    }));
    let bytes = hostile_shapes::file(&objects, 1, "");
    let outcome = hostile_shapes::in_a_child(bounds(), move || {
        let document = Document::open(bytes).expect("the table is exact");
        let page = Pages::new(&document).get(0).expect("page one");
        let original = ObjectId {
            number: 4,
            generation: 0,
        };
        let states = pdf_model::annotation_state::states(&document, &page, original);
        assert_eq!(states.len(), REPLIES, "one state per user");
    });
    println!("B14: processor {:?}", outcome.processor);
    outcome.assert_within_bounds();
}
