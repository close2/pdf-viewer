//! A check box's or a radio button's single normal appearance stream, written as the one entry of a
//! subdictionary under the state the file itself names (ADR 6797).
//!
//! The expected values come from three clauses. ISO 19005-2 section 6.3.3 and ISO 19005-4 section
//! 6.3.3 require a button widget's `/N` to be a subdictionary of appearance states. ISO 32000-2
//! §12.5.5 draws a single stream whatever state the annotation is in, and §12.7.5.2.3 makes the
//! off state's appearance optional and the `/AS` entry what selects the appearance, `/V` where the
//! two agree. So where the widget states its state — its own `/AS`, or the `/V` of a field that is
//! this widget alone — the subdictionary holding the producer's stream under that name draws what
//! the page drew. Where it states none, the name would be the conversion's choice of the field's
//! value, and the refusal stands.

use super::{
    Because, Conforming, Decision, Flavour, Level, Rewrite, Target, Verdict, decision, holds,
    to_part_four, to_part_two,
};
use pdf_syntax::Document;
use pdf_syntax::object::{Dictionary, Object, ObjectId};

/// An empty form `XObject`, the producer's one normal appearance.
const STREAM: &str =
    "<< /Type /XObject /Subtype /Form /BBox [0 0 80 80] /Length 0 >>\nstream\n\nendstream";

/// A page holding `widget` as object 6 and its one stream as object 7, plus `more`.
fn source(widget: &str, more: &[&str], part_two: bool) -> Vec<u8> {
    let mut objects = vec![widget.to_owned(), STREAM.to_owned()];
    objects.extend(more.iter().map(|object| (*object).to_owned()));
    let base = if part_two {
        Conforming::part_two()
    } else {
        Conforming::default()
    };
    Conforming {
        page: "/Annots [6 0 R]".to_owned(),
        objects,
        ..base
    }
    .build()
}

/// The written widget's `/AS` and its `/N` subdictionary.
fn written_states(output: Vec<u8>) -> (Vec<u8>, Dictionary, Document) {
    let written = Document::open(output).expect("the output opens");
    let widget = (1..64)
        .filter_map(|number| written.get(ObjectId::new(number, 0)).as_dict().cloned())
        .find(|dict| {
            written
                .get_key(dict, "Subtype")
                .as_name()
                .is_some_and(|subtype| subtype.as_bytes() == b"Widget")
        })
        .expect("the widget is written");
    let state = written.get_key(&widget, "AS");
    let state = state
        .as_name()
        .expect("an AS is written")
        .as_bytes()
        .to_vec();
    let appearance = written.get_key(&widget, "AP");
    let normal = written.get_key(appearance.as_dict().expect("an AP"), "N");
    let normal = normal.as_dict().expect("N is a subdictionary").clone();
    (state, normal, written)
}

/// The `/N` holds `state` alone, and that entry is a stream.
fn holds_the_stream_alone(normal: &Dictionary, state: &[u8], written: &Document) {
    assert_eq!(normal.len(), 1, "the subdictionary holds the one stream");
    let (name, value) = normal.iter().next().expect("one entry");
    assert_eq!(name.as_bytes(), state, "under the state AS selects");
    assert!(
        matches!(written.resolve(value), Object::Stream(_)),
        "and the entry is the stream"
    );
}

#[test]
fn a_check_boxs_single_stream_is_written_under_the_state_its_as_names() {
    // Isartor `6-3-4-t01-fail-f`'s shape: `/AS /on`, `/V /on`, and `/N` one stream.
    let widget = "<< /Type /Annot /Subtype /Widget /FT /Btn /T (Box) /Rect [10 10 90 90] /F 4 \
                  /V /on /AS /on /AP << /N 7 0 R >> >>";
    for (part_two, target) in [
        (false, Target::Four(Flavour::Plain)),
        (true, Target::Two(Level::B)),
    ] {
        let bytes = source(widget, &[], part_two);
        let (report, output) = if part_two {
            to_part_two(&bytes)
        } else {
            to_part_four(&bytes)
        };
        assert!(
            matches!(
                decision(&report, "annotations/normal-appearance-shape"),
                Decision::Stated {
                    rewrite: Rewrite::NormalAppearanceFromState,
                    ..
                }
            ),
            "{target:?}: {:?}",
            decision(&report, "annotations/normal-appearance-shape")
        );
        let output = output.expect("nothing is lost, so nothing is authorised");
        let held = holds(&output, target);
        assert_eq!(held.verdict(), Verdict::Conforms, "{}", held.render());
        let (state, normal, written) = written_states(output);
        assert_eq!(state, b"on", "the AS is the file's own");
        holds_the_stream_alone(&normal, b"on", &written);
    }
}

#[test]
fn where_as_and_v_disagree_the_as_names_the_state() {
    // §12.7.5.2.3: where the two are not equal, the `/AS` is what determines the appearance used.
    let widget = "<< /Type /Annot /Subtype /Widget /FT /Btn /T (Box) /Rect [10 10 90 90] /F 4 \
                  /V /Yes /AS /Off /AP << /N 7 0 R >> >>";
    let (report, output) = to_part_four(&source(widget, &[], false));
    assert!(matches!(
        decision(&report, "annotations/normal-appearance-shape"),
        Decision::Stated { .. }
    ));
    let (state, normal, written) = written_states(output.expect("written"));
    assert_eq!(state, b"Off");
    holds_the_stream_alone(&normal, b"Off", &written);
}

#[test]
fn a_widget_that_is_its_whole_field_takes_its_state_from_the_fields_value() {
    // A widget merged with its field (§12.5.6.19) whose `/V` names the state and which states no
    // `/AS`: the value is this one widget's, and Table 166's `/AS` is written to select it.
    let widget = "<< /Type /Annot /Subtype /Widget /FT /Btn /T (Box) /Rect [10 10 90 90] /F 4 \
                  /V /Yes /AP << /N 7 0 R >> >>";
    let (report, output) = to_part_four(&source(widget, &[], false));
    assert!(matches!(
        decision(&report, "annotations/normal-appearance-shape"),
        Decision::Stated { .. }
    ));
    let output = output.expect("written");
    let held = holds(&output, Target::Four(Flavour::Plain));
    assert_eq!(held.verdict(), Verdict::Conforms, "{}", held.render());
    let (state, normal, written) = written_states(output);
    assert_eq!(state, b"Yes", "the AS written is the field's value");
    holds_the_stream_alone(&normal, b"Yes", &written);
}

#[test]
fn a_radio_kid_stating_no_state_of_its_own_stays_refused() {
    // §12.7.5.2.4: the parent's `/V` names the on state of whichever kid is on, so it does not say
    // which state this kid is in.
    let widget = "<< /Type /Annot /Subtype /Widget /Parent 8 0 R /Rect [10 10 90 90] /F 4 \
                  /AP << /N 7 0 R >> >>";
    let parent = "<< /FT /Btn /Ff 49152 /T (Choice) /V /First /Kids [6 0 R] >>";
    let (report, output) = to_part_four(&source(widget, &[parent], false));
    let Decision::Refused(Because::NotBuiltYet(why)) =
        decision(&report, "annotations/normal-appearance-shape")
    else {
        panic!(
            "the kid keeps its refusal: {:?}",
            decision(&report, "annotations/normal-appearance-shape")
        );
    };
    assert!(why.contains("radio button"), "{why}");
    assert!(output.is_none(), "and no file is written");
}

#[test]
fn a_check_box_stating_neither_as_nor_v_stays_refused() {
    // Nothing in the file names the state, so the one name the subdictionary would hold is the
    // conversion's choice of the field's value.
    let widget = "<< /Type /Annot /Subtype /Widget /FT /Btn /T (Box) /Rect [10 10 90 90] /F 4 \
                  /AP << /N 7 0 R >> >>";
    let (report, output) = to_part_four(&source(widget, &[], false));
    let Decision::Refused(Because::NotBuiltYet(why)) =
        decision(&report, "annotations/normal-appearance-shape")
    else {
        panic!("the check box keeps its refusal");
    };
    assert!(why.contains("check box"), "{why}");
    assert!(output.is_none(), "and no file is written");
}
