//! What a hostile forms-data file can make the reader do, each case run alone in a child process
//! under a processor-time bound (review 2498's harness C8, ADR 4325).
//!
//! The finding is review 2496's B12: XFDF 3.0's `<fields>` and `<field>` elements nest, and an
//! unnamed one adds no name to a field's path, so `MAX_FIELD_DEPTH` never sees it. Closing a
//! `<value>` searched every open element for the field it belongs to, so a million unnamed
//! `<fields>` around a million values was a million million steps in the host, on an import.

use std::time::Duration;

use crate::hostile_shapes::{self, Bounds};

/// A hundred thousand nested `<fields>` around one unnamed `<field>` holding a hundred thousand
/// empty `<value>`s: read within its processor time, and the nesting cut is named on `owed`.
#[test]
fn deeply_nested_unnamed_fields_are_read_in_bounded_time_and_cut_by_name() {
    const DEPTH: usize = 100_000;
    let outcome =
        hostile_shapes::in_a_child(Bounds::new(Duration::from_secs(5), usize::MAX), || {
            let mut xfdf = String::from(
                "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
             <xfdf xmlns=\"http://ns.adobe.com/xfdf/\">",
            );
            xfdf.push_str(&"<fields>".repeat(DEPTH));
            xfdf.push_str("<field>");
            xfdf.push_str(&"<value></value>".repeat(DEPTH));
            xfdf.push_str("</field>");
            xfdf.push_str(&"</fields>".repeat(DEPTH));
            xfdf.push_str("</xfdf>");
            let data = pdf_model::xfdf::read(xfdf.as_bytes());
            let owed = data.map(|data| data.owed);
            assert!(
                owed.as_ref()
                    .is_ok_and(|owed| owed.iter().any(|line| line.contains("deeper"))),
                "the nesting past the bound is named: {owed:?}"
            );
        });
    outcome.assert_within_bounds();
}

/// The control: a named field inside a few unnamed `<fields>` still receives its value.
#[test]
fn a_named_field_inside_unnamed_fields_still_receives_its_value() {
    let xfdf = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
                <xfdf xmlns=\"http://ns.adobe.com/xfdf/\"><fields><fields>\
                <field name=\"a\"><fields><value>kept</value></fields></field>\
                </fields></fields></xfdf>";
    let data = pdf_model::xfdf::read(xfdf.as_bytes()).expect("well-formed XFDF");
    let field = data
        .fields
        .iter()
        .find(|field| field.name == "a")
        .expect("the named field is read");
    assert!(
        field.value.is_some(),
        "its value reaches it through an unnamed element"
    );
}

/// Review 2496's B02: an FDF `/Fields` tree of a hundred nameless nodes, each naming the next
/// twice in its `/Kids`. No node states a `/T`, so a bound counting named fields never fired and
/// the walk took 2^100 paths in the host, on an import. Walked once per node, it ends at the depth
/// bound, and that cut is named on `owed` and recorded on the file's channel.
#[test]
fn a_nameless_field_tree_named_twice_a_level_is_walked_once_and_cut_by_name() {
    let outcome =
        hostile_shapes::in_a_child(Bounds::new(Duration::from_secs(5), usize::MAX), || {
            let mut objects = vec![b"<< /FDF << /Fields [2 0 R] >> >>".to_vec()];
            objects.extend(hostile_shapes::chain(2, 100, |_, next| match next {
                Some(next) => format!("<< /Kids [{next} 0 R {next} 0 R] >>").into_bytes(),
                None => b"<< >>".to_vec(),
            }));
            let document = pdf_syntax::Document::open(hostile_shapes::file(&objects, 1, ""))
                .expect("the file opens");
            let data = pdf_model::forms_data::FormsData::read(&document).expect("an FDF file");
            assert!(data.fields.is_empty(), "no node names a field");
            assert!(
                data.owed.iter().any(|line| line.contains("nested deeper")),
                "the depth cut is named: {:?}",
                data.owed
            );
            let cuts: Vec<_> = document.cuts().iter().map(|cut| cut.bound.name).collect();
            assert_eq!(cuts, ["model/fdf-field-tree-depth"]);
        });
    outcome.assert_within_bounds();
}
