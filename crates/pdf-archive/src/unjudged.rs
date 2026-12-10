//! What a verdict did not judge, named by object.
//!
//! A row whose [`crate::Check`] is `Unchecked` is listed in every report under *not checked*, with
//! its reason, and that is a sentence about the *requirement*. It says nothing about the file in
//! front of the reader: a font-program row that is unchecked is a gap in every verdict, and a gap
//! that matters only where the file holds a font program. This module answers the second
//! question — **which objects of this file fall under a row that judged none of them** — for the
//! unchecked rows whose population this crate can walk.
//!
//! # Why it exists
//!
//! Review 2320's L11. The converter validates its output a second time and writes a file only if
//! that verdict conforms, and that second verdict licenses everything the conversion wrote. Four
//! of the objects the converter writes fall under unchecked rows: a font program it restated,
//! re-keyed, packed or substituted; an ICC profile it synthesised or whose header it restated, in
//! a colour space or as an output intent's destination profile; and an XMP packet it wrote fresh.
//! A defect in any of those writers produces a file that claims `pdfaid` conformance under a
//! verdict that never looked at the defect. The rows stay unchecked for the reasons they give —
//! three ICC texts and most of ISO 16684-1 are not held, and no validator of sfnt, CFF or Type 1
//! is in this tree — so what can be done is to make the verdict **say by name** which objects it
//! did not judge, and that is [`unjudged`]. A converter intersects the list with the objects it
//! wrote, and the intersection is what its licence did not cover (ADR 5637).
//!
//! # What it is not
//!
//! Not a finding. A place here is not a departure and does not move [`crate::Report::verdict`]:
//! the row did not judge the object, which is exactly the claim, and a report that counted these
//! as failures would refuse every PDF/A file that holds a font.
//!
//! Not every unchecked row either. A row whose subject is not an object — a whole clause family,
//! a population of signatures, a script boundary — has nothing to name, and is absent from
//! `POPULATIONS` for that reason; its reason under *not checked* is the whole of what can be said.

use pdf_syntax::Document;

use crate::Examination;
use crate::finding::{Findings, Named};
use crate::report::{Outcome, Report};
use crate::table::{fonts, graphics, metadata};

/// One unchecked row's objects in one file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unjudged {
    /// The row's identifier, as [`crate::Judgement::id`] states it.
    pub id: &'static str,
    /// The objects the row would have judged, under the bounds [`Named`] keeps.
    pub named: Named,
}

/// A walk that records one place per object an unchecked row's sentence is about.
type Population = fn(&Examination<'_>, &mut Findings);

/// The unchecked rows whose population this crate can walk, each with its walk.
///
/// Held to the table by a test in both directions that matter: every identifier here is a row
/// that exists and is `Unchecked`, so a row that becomes checked has to leave this list in the
/// same change.
pub(crate) static POPULATIONS: &[(&str, Population)] = &[
    (
        "fonts/font-programs-conform-to-their-own-specifications",
        fonts::programs_not_judged,
    ),
    (
        "graphics/destination-profile-conforms-to-an-icc-edition",
        graphics::destination_profiles_not_judged,
    ),
    (
        "graphics/icc-profiles-conform-to-a-permitted-edition",
        graphics::profiles_not_judged,
    ),
    (
        "graphics/icc-profiles-conform-to-the-version-they-name",
        graphics::profiles_not_judged,
    ),
    (
        "metadata/xmp-packets-meet-the-xmp-serialisation",
        metadata::packets_not_judged,
    ),
];

/// The objects of `document` that `report`'s unchecked rows did not judge, one entry a row that
/// names at least one, in the report's order.
///
/// `report` is the verdict over `document` — [`crate::check`]'s answer for it — and is read only
/// for which rows bound its target and came back unchecked, so a row the target does not bind
/// names nothing here either.
#[must_use]
pub fn unjudged(document: &Document, report: &Report) -> Vec<Unjudged> {
    let exam = Examination::new(document, report.target);
    report
        .judgements
        .iter()
        .filter(|judgement| matches!(judgement.outcome, Outcome::Unchecked(_)))
        .filter_map(|judgement| {
            let (_, walk) = POPULATIONS.iter().find(|(id, _)| *id == judgement.id)?;
            let mut findings = Findings::default();
            walk(&exam, &mut findings);
            (findings.seen() > 0).then(|| Unjudged {
                id: judgement.id,
                named: findings.named().clone(),
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use std::fmt::Write as _;

    use pdf_syntax::{Document, ObjectId};

    use super::{POPULATIONS, unjudged};
    use crate::requirement::Check;
    use crate::target::{Level, Target};

    /// A file built from its objects, numbered from 1, with `/Root 1 0 R`.
    fn document(objects: &[&str]) -> Document {
        let mut out = String::from("%PDF-1.7\n");
        let mut offsets = Vec::new();
        for (index, body) in objects.iter().enumerate() {
            offsets.push(out.len());
            let _ = write!(out, "{} 0 obj\n{body}\nendobj\n", index.saturating_add(1));
        }
        let xref_at = out.len();
        let _ = write!(
            out,
            "xref\n0 {}\n0000000000 65535 f \n",
            objects.len().saturating_add(1)
        );
        for offset in &offsets {
            let _ = writeln!(out, "{offset:010} 00000 n ");
        }
        let _ = write!(
            out,
            "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref_at}\n%%EOF\n",
            objects.len().saturating_add(1)
        );
        Document::open(out.into_bytes()).expect("the fixture is a valid file")
    }

    /// Every row [`POPULATIONS`] names exists and is unchecked: a row that becomes checked judges
    /// its objects, and naming them here as unjudged would then be false.
    #[test]
    fn every_population_belongs_to_an_unchecked_row() {
        for (id, _) in POPULATIONS {
            let row = crate::table::requirements()
                .find(|row| row.id == *id)
                .unwrap_or_else(|| panic!("{id} is a row of the table"));
            assert!(
                matches!(row.check, Check::Unchecked(_)),
                "{id} is checked, so its objects are judged"
            );
        }
    }

    /// The objects each of review 2320 L11's rows did not judge, named by object: the font
    /// program under its descriptor's key, the colour space's profile, the output intent's
    /// destination profile and the catalog's metadata stream. Nothing else in the file is named,
    /// and the verdict is not moved by any of it.
    #[test]
    fn each_object_an_unchecked_row_did_not_judge_is_named() {
        let document = document(&[
            "<< /Type /Catalog /Pages 2 0 R /Metadata 6 0 R /OutputIntents [7 0 R] >>",
            "<< /Type /Pages /Count 1 /Kids [3 0 R] >>",
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 10 10] \
               /Resources << /ColorSpace << /CS0 [/ICCBased 5 0 R] >> >> >>",
            "<< /Type /FontDescriptor /FontName /F /Flags 32 /FontFile2 8 0 R >>",
            "<< /N 3 /Length 0 >>\nstream\n\nendstream",
            "<< /Type /Metadata /Subtype /XML /Length 0 >>\nstream\n\nendstream",
            "<< /Type /OutputIntent /S /GTS_PDFA1 /DestOutputProfile 5 0 R >>",
            "<< /Length 0 >>\nstream\n\nendstream",
        ]);
        let report = crate::check(&document, Target::Two(Level::B));
        let found: Vec<(&str, Vec<u32>)> = unjudged(&document, &report)
            .iter()
            .map(|entry| {
                (
                    entry.id,
                    entry
                        .named
                        .objects()
                        .iter()
                        .map(|id: &ObjectId| id.number)
                        .collect(),
                )
            })
            .collect();
        assert_eq!(
            found,
            [
                (
                    "graphics/destination-profile-conforms-to-an-icc-edition",
                    vec![5]
                ),
                (
                    "graphics/icc-profiles-conform-to-a-permitted-edition",
                    vec![5]
                ),
                (
                    "fonts/font-programs-conform-to-their-own-specifications",
                    vec![8]
                ),
                ("metadata/xmp-packets-meet-the-xmp-serialisation", vec![6]),
            ]
        );
    }

    /// A file holding none of those objects names nothing: the list is about the file, and an
    /// unchecked row with no object under it in this file is not a gap in this verdict.
    #[test]
    fn a_file_without_those_objects_names_nothing() {
        let document = document(&[
            "<< /Type /Catalog /Pages 2 0 R >>",
            "<< /Type /Pages /Count 0 /Kids [] >>",
        ]);
        let report = crate::check(&document, Target::Two(Level::B));
        assert!(
            report.unchecked().next().is_some(),
            "rows are still unchecked"
        );
        assert_eq!(unjudged(&document, &report), []);
    }
}
