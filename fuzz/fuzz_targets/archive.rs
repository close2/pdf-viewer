//! Fuzzes the PDF/A validator: `pdf_archive::check` at every target ISO 19005 parts 2 and 4 name,
//! and the survey of constructs past ISO 32000-1 (`pdf_archive::version_survey::VersionSurvey`), over a document
//! opened from untrusted bytes (review 2366, Z08).
//!
//! The validator adds no reader of its own, but it is the widest *caller* of the readers this tree
//! has: one content walk over every page, form, pattern, Type 3 glyph procedure and appearance
//! stream, the colour spaces and ICC profiles they select, every font program and `CMap`, the
//! structure tree, the metadata packet, the signature fields and the embedded files. A document a
//! user asks about is exactly as hostile as one they ask to see, so the validator is held to the
//! property the viewer is: it terminates and never panics, whatever the file says.
//!
//! The document is opened under `Limits::DEFAULT`, the limits every window opens with,
//! rather than under the lowered ones the syntax targets use — review 2366's
//! Z05 names that difference as a defect of theirs, and this target does not repeat it.
//!
//! Beyond never panicking, three properties, each something the crate's own documentation states:
//!
//! - **A report judges every requirement that binds its target, and nothing else, in table
//!   order.** `pdf_archive::check`'s comment: "an inapplicable requirement is not a met one".
//! - **A failure counts at least the places it names.** `Outcome::Failed` keeps a prefix of what
//!   the predicate found; a prefix longer than its whole is a miscount.
//! - **The survey finishes inside its own bound.** `VersionSurvey::visits` never passes
//!   `pdf_archive::version_survey::VISITS`, the bound that stops it.

#![no_main]

use libfuzzer_sys::fuzz_target;
use pdf_archive::version_survey::{VISITS, VersionSurvey};
use pdf_archive::{Examination, Outcome, Target, check, table};
use pdf_syntax::{Document, Limits};

fuzz_target!(|data: &[u8]| {
    let Ok(document) = Document::open_with_limits(data.to_vec(), Limits::DEFAULT) else {
        return;
    };

    for target in Target::ALL {
        let report = check(&document, target);

        let judged: Vec<&str> = report.judgements.iter().map(|j| j.id).collect();
        let binding: Vec<&str> = table::binding(target).map(|r| r.id).collect();
        assert_eq!(
            judged, binding,
            "the report at {target:?} judges other rows than bind"
        );

        for judgement in &report.judgements {
            if let Outcome::Failed { places, total } = &judgement.outcome {
                assert!(
                    places.len() <= *total,
                    "{} names {} places of a failure it counts {total} of",
                    judgement.id,
                    places.len()
                );
            }
        }

        let survey = VersionSurvey::of(&Examination::new(&document, target));
        assert!(
            survey.visits() <= VISITS,
            "the survey read {} values past its bound of {VISITS}",
            survey.visits()
        );
    }
});
