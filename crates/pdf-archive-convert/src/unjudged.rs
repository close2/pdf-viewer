//! Which of this conversion's own writings the second verdict did not judge.
//!
//! The converter writes a file only where a second validation of its output conforms, and that
//! verdict is the licence for everything it wrote. Four of the validator's rows are `Unchecked` for
//! reasons they state — font programs against their own formats, ICC profiles against two editions
//! this tree does not hold, a destination profile likewise, XMP packets against ISO 16684-1's
//! serialisation — and the converter writes objects under every one of them: a font program it
//! restated, packed or substituted, a profile it synthesised or whose header it restated, a packet
//! it wrote fresh. [`pdf_archive::unjudged()`] names, for a file and its verdict, every object those
//! rows did not judge. This module narrows that list to the objects **this conversion wrote**, which
//! is the part of the gap the conversion answers for (review 2320's L11, ADR 5637, ADR 5677).
//!
//! # What counts as written
//!
//! An object of the output under such a row is the conversion's writing unless the source holds a
//! stream with the same bytes between `stream` and `endstream`, under the same `/Filter` and
//! `/DecodeParms`, among the objects the *source's* verdict names under the same rows. Bytes rather
//! than object numbers, because the output is numbered afresh and a settling pass converts the first
//! output once more, so no number survives from the source to the file written. A stream the
//! conversion only re-encoded is counted as written: those bytes are this program's.
//!
//! The comparison errs one way only. Each list is bounded by `pdf_archive`'s `Named`, so a source
//! holding more objects under these rows than that bound names fewer than it holds, and an output
//! object matching one of the unnamed is counted as written. That says the licence did not judge
//! an object, which is true of every object in the list whoever wrote it; it never says a writing
//! was the producer's.

use std::collections::HashMap;

use pdf_syntax::Document;
use pdf_syntax::object::{Object, ObjectId};
use pdf_syntax::shared_bytes::SharedBytes;

use super::report::UnjudgedWriting;

/// What a stream's bytes are read through: its resolved `/Filter` and `/DecodeParms`.
type Coding = (Object, Object);

/// The objects `output` holds under an unchecked row of `held` that `source`, under the rows of
/// `input`, does not hold byte for byte — one entry per row that names at least one, in the
/// verdict's order.
///
/// `input` is the verdict over `source` and `held` the verdict over `output`, both under the
/// conversion's target.
pub(super) fn writings(
    source: &Document,
    input: &pdf_archive::Report,
    output: &Document,
    held: &pdf_archive::Report,
) -> Vec<UnjudgedWriting> {
    let in_output = pdf_archive::unjudged(output, held);
    if in_output.is_empty() {
        return Vec::new();
    }
    // Keyed by the stream's bytes, so each output object costs one lookup rather than a scan of
    // the source's population (`doc/adr/5647`'s reason).
    let mut carried: HashMap<SharedBytes, Vec<Coding>> = HashMap::new();
    for row in pdf_archive::unjudged(source, input) {
        for id in row.named.objects() {
            if let Some((data, coding)) = stream_of(source, *id) {
                carried.entry(data).or_default().push(coding);
            }
        }
    }
    in_output
        .into_iter()
        .filter_map(|row| {
            let objects: Vec<ObjectId> = row
                .named
                .objects()
                .iter()
                .copied()
                .filter(|id| {
                    !stream_of(output, *id).is_some_and(|(data, coding)| {
                        carried
                            .get(&data)
                            .is_some_and(|codings| codings.contains(&coding))
                    })
                })
                .collect();
            let cut_short = row.named.cut_short();
            (!objects.is_empty() || cut_short).then_some(UnjudgedWriting {
                requirement: row.id,
                objects,
                cut_short,
            })
        })
        .collect()
}

/// The stored bytes of the stream `id` names, with the coding they are read through, or `None`
/// where `id` is not a stream.
fn stream_of(document: &Document, id: ObjectId) -> Option<(SharedBytes, Coding)> {
    let object = document.get(id);
    let stream = object.as_stream()?;
    let coding = (
        document.get_key(&stream.dict, "Filter"),
        document.get_key(&stream.dict, "DecodeParms"),
    );
    Some((stream.data.clone(), coding))
}

#[cfg(test)]
mod tests {
    use std::fmt::Write as _;

    use pdf_archive::{Flavour, Target};
    use pdf_syntax::Document;

    use super::writings;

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
        Document::open(out.into_bytes()).expect("the test file opens")
    }

    /// One page drawing with an embedded TrueType font whose program is `program`.
    fn with_program(program: &str) -> Document {
        let length = program.len();
        document(&[
            "<< /Type /Catalog /Pages 2 0 R >>",
            "<< /Type /Pages /Kids [3 0 R] /Count 1 >>",
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 10 10] \
             /Resources << /Font << /F1 4 0 R >> >> /Contents 6 0 R >>",
            "<< /Type /Font /Subtype /TrueType /BaseFont /Planted /FirstChar 32 /LastChar 32 \
             /Widths [500] /FontDescriptor 5 0 R >>",
            "<< /Type /FontDescriptor /FontName /Planted /Flags 32 /FontBBox [0 0 1 1] \
             /ItalicAngle 0 /Ascent 1 /Descent 0 /CapHeight 1 /StemV 1 /FontFile2 7 0 R >>",
            "<< /Length 21 >>\nstream\nBT /F1 1 Tf (x) Tj ET\nendstream",
            &format!("<< /Length {length} >>\nstream\n{program}\nendstream"),
        ])
    }

    /// The four kinds of object under ADR 5637's rows are counted the same way; a font program
    /// stands for them.
    const ROW: &str = "fonts/font-programs-conform-to-their-own-specifications";

    /// L11's converter half: an output object under an unchecked row that the source does not
    /// hold is named as this conversion's writing, and one the source holds byte for byte is not.
    #[test]
    fn a_written_object_the_licence_did_not_judge_is_named_and_a_carried_one_is_not() {
        let target = Target::Four(Flavour::Plain);
        let source = with_program("the producer's bytes");
        let input = pdf_archive::check(&source, target);
        assert!(
            pdf_archive::unjudged(&source, &input)
                .iter()
                .any(|row| row.id == ROW),
            "the source holds a font program its verdict did not judge"
        );

        let carried = with_program("the producer's bytes");
        let held = pdf_archive::check(&carried, target);
        assert_eq!(
            writings(&source, &input, &carried, &held),
            [],
            "the same bytes are the producer's, whoever numbered them"
        );

        let restated = with_program("this program's bytes");
        let held = pdf_archive::check(&restated, target);
        let named = writings(&source, &input, &restated, &held);
        let program = restated.defined_id(7);
        assert!(
            named
                .iter()
                .any(|row| row.requirement == ROW && row.objects == [program]),
            "a program whose bytes the source does not hold is the conversion's: {named:?}"
        );
    }

    /// A file with none of the objects these rows are about names nothing, whatever the source.
    #[test]
    fn an_output_without_those_objects_names_nothing() {
        let target = Target::Four(Flavour::Plain);
        let source = with_program("the producer's bytes");
        let input = pdf_archive::check(&source, target);
        let bare = document(&[
            "<< /Type /Catalog /Pages 2 0 R >>",
            "<< /Type /Pages /Kids [3 0 R] /Count 1 >>",
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 10 10] >>",
        ]);
        let held = pdf_archive::check(&bare, target);
        assert_eq!(writings(&source, &input, &bare, &held), []);
    }
}
