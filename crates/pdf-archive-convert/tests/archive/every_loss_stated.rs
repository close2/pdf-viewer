//! Every loss `state-every-loss` takes reaches the page it appends (`doc/adr/3995`, review 2320
//! finding L06, the owner's answer A1177).
//!
//! The profile's sentence is *keep what can be kept, and state every loss taken on an appended
//! page*, and `doc/scope-ratifications.md`'s first amendment admits that page where it states what
//! an archival conversion removed in facts computed from the file and a fixed vocabulary naming
//! the requirement and the loss. So each test converts a source, reads the output back, holds it
//! to the target again, and reads the statement's text off the page the report names: the
//! requirement, the loss word and each place the source's own verdict names, every one computed
//! here from the source rather than copied from the converter.

use super::statement::{holds_fact, stated};
use super::*;
use pdf_archive_convert::{Configuration, StatementPage};

/// The plan the shipped `state-every-loss` makes at `target`, with the authorisations its
/// `discard` steps stand for.
pub(super) fn state_every_loss(target: Target) -> ArchivePlan {
    let text = pdf_archive_convert::profiles::named("state-every-loss")
        .expect("a shipped profile")
        .text;
    let config = Configuration::read(text, target).expect("it reads");
    ArchivePlan {
        authorised: config.authorisations(target),
        ..plan_from(text, target)
    }
}

/// A part 2 page whose widget runs a script when it is activated: ISO 19005-2 section 6.4.1 forbids
/// the widget's `/A` and section 6.5.1 the JavaScript action it names.
fn a_widget_running_a_script() -> Vec<u8> {
    Conforming {
        page: "/Annots [7 0 R]".to_owned(),
        catalog: "/AcroForm << /Fields [7 0 R] >>".to_owned(),
        objects: vec![
            "<< /Type /Action /S /JavaScript /JS (app.alert\\(1\\)) >>".to_owned(),
            "<< /Type /Annot /Subtype /Widget /FT /Btn /T (b) /Rect [0 0 10 10] /F 4 \
             /A 6 0 R /AP << /N << /Off 8 0 R >> >> /AS /Off >>"
                .to_owned(),
            "<< /Type /XObject /Subtype /Form /BBox [0 0 10 10] /Resources << >> /Length 0 >>\
             \nstream\n\nendstream"
                .to_owned(),
        ],
        contents: Some((String::new(), PAINTS_IN_DEVICE_RGB.to_vec())),
        ..Conforming::part_two()
    }
    .build()
}

/// A page painting in `DeviceRGB`, so that the conversion gives the file the output intent the
/// statement page's text needs (Table 51's initial `DeviceGray`, ISO 19005-2 section 6.2.4.3).
pub(super) const PAINTS_IN_DEVICE_RGB: &[u8] = b"1 0 0 rg 10 10 50 50 re f";

/// The statement the report names, and the output it is a page of.
pub(super) fn converted_with_statement(
    source: &[u8],
    target: Target,
) -> (Converted, Vec<u8>, StatementPage) {
    let (report, output) = convert_with_plan(source, &state_every_loss(target));
    let output = output.unwrap_or_else(|| panic!("{}", conversion(&report).render()));
    assert_eq!(
        holds(&output, target).verdict(),
        Verdict::Conforms,
        "{target}: {}",
        conversion(&report).render()
    );
    let statement = conversion(&report)
        .statement
        .clone()
        .unwrap_or_else(|| panic!("{target}: no statement: {}", conversion(&report).render()));
    (report, output, statement)
}

/// Every fact the page owes one requirement the source fails, computed from the source's own
/// verdict: the identifier, the loss word, and each place the verdict names.
pub(super) fn assert_requirement_stated(
    page: &str,
    source: &[u8],
    target: Target,
    id: &str,
    loss: &str,
) {
    assert!(
        holds_fact(page, &format!("Requirement: {id}")),
        "{target}: {id} is not on the page: {page}"
    );
    assert!(
        holds_fact(page, &format!("Loss: {loss},")),
        "{target}: {loss} is not on the page: {page}"
    );
    let verdict = holds(source, target);
    let judgement = verdict
        .failures()
        .find(|judgement| judgement.id == id)
        .unwrap_or_else(|| panic!("{target}: the source does not fail {id}"));
    let Outcome::Failed { places, .. } = &judgement.outcome else {
        panic!("{target}: {id} did not fail");
    };
    for finding in places {
        let object = finding
            .place
            .object
            .map(|object| format!("object {} {}", object.number, object.generation));
        if let Some(object) = object {
            assert!(
                holds_fact(page, &format!("Failed at: {object}")),
                "{target}: {id} at {object} is not on the page: {page}"
            );
        }
    }
}

#[test]
fn a_widgets_script_is_removed_and_both_requirements_it_failed_are_stated_on_the_page() {
    // 2320-L06 and L07: the profile discards a widget's action as `as-if-printed` does, and states
    // it, where it used to stop at the widget row and pass the statement over at the action row.
    let source = a_widget_running_a_script();
    let target = Target::Two(Level::B);
    let (report, output, statement) = converted_with_statement(&source, target);
    for site in [
        "forms/no-action-on-widget-or-field",
        "actions/no-javascript-action",
    ] {
        assert!(
            statement.sites.contains(&site),
            "{site} is listed: {:?}",
            statement.sites
        );
    }
    let page = stated(&output, &statement);
    assert_requirement_stated(
        &page,
        &source,
        target,
        "forms/no-action-on-widget-or-field",
        "interactive-behaviour",
    );
    assert_requirement_stated(
        &page,
        &source,
        target,
        "actions/no-javascript-action",
        "interactive-behaviour",
    );
    assert!(
        !String::from_utf8_lossy(&output).contains("/JavaScript"),
        "the script is gone"
    );
    assert!(
        conversion(&report).unstated.is_empty(),
        "nothing was handed on unstated: {:?}",
        conversion(&report).unstated
    );
}

#[test]
fn an_encrypted_source_states_the_encryption_it_lost_on_the_page() {
    // 2320-L06: `file-structure/no-encryption` keeps `/Encrypt` out of the output, and the loss
    // `encryption` reaches the page beside the report. Part 4 alone, as `recovered.rs`'s own
    // encrypted source is: the handler this tree writes is a PDF 2.0 construct.
    let source = recovered::encrypted(
        &Conforming {
            contents: Some((String::new(), PAINTS_IN_DEVICE_RGB.to_vec())),
            ..Conforming::default()
        }
        .build(),
    );
    let target = Target::Four(Flavour::Plain);
    let (_, output, statement) = converted_with_statement(&source, target);
    assert!(
        statement.sites.contains(&"file-structure/no-encryption"),
        "{:?}",
        statement.sites
    );
    // The source is opened decrypted, so its own verdict names no place; the page states the
    // requirement and the loss, and the count of the place the source's trailer held.
    let page = stated(&output, &statement);
    assert!(
        holds_fact(&page, "Requirement: file-structure/no-encryption"),
        "{page}"
    );
    assert!(holds_fact(&page, "Loss: encryption,"), "{page}");
}
