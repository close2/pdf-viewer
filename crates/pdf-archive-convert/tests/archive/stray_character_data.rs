//! Character data an XMP packet holds outside every simple value is cut out, and every property
//! stays (`doc/adr/3913`).
//!
//! ISO 19005-2 section 6.6.2.1 and ISO 19005-4 section 6.7.2.1 send a packet to ISO 16684-1,
//! whose section 7.2 admits only white space anywhere but the leaf element of a simple value. Text
//! directly inside an `rdf:Description`, or beside the `rdf:li` items of an array, expresses no
//! value, so the packet without it states what it stated with it.

use super::*;

const ROW: &str = "metadata/xmp-character-data-only-in-simple-values";

/// The target's identification packet with two stray runs: plain text directly inside the
/// description, and a `CDATA` section beside the items of a `dc:subject` bag.
fn stray_packet(target: Target) -> String {
    identification(target)
        .replace(
            "xmlns:pdfaid=",
            "xmlns:dc=\"http://purl.org/dc/elements/1.1/\" xmlns:pdfaid=",
        )
        .replace(
            "\n</rdf:Description>",
            "\nloose text &amp; more\n\
             <dc:subject><rdf:Bag><![CDATA[stray]]><rdf:li>kept</rdf:li></rdf:Bag></dc:subject>\n\
             </rdf:Description>",
        )
}

#[test]
fn character_data_outside_a_simple_value_is_cut_and_the_properties_stay() {
    for target in [Target::Two(Level::B), Target::Four(Flavour::Plain)] {
        let packet = stray_packet(target);
        let base = match target.part() {
            pdf_archive::Part::Two => Conforming::part_two(),
            pdf_archive::Part::Four => Conforming::default(),
        };
        let source = Conforming {
            metadata: Packet::Stated(packet),
            ..base
        }
        .build();
        let before = holds(&source, target);
        assert!(
            before.failures().any(|failed| failed.id == ROW),
            "{target:?}: the witness fails the row before anything is converted"
        );

        let (report, output) = convert(&source, target, Authorisations::default());
        assert!(
            matches!(
                decision(&report, ROW),
                Decision::Stated {
                    rewrite: Rewrite::StrayCharacterDataRemoved,
                    ..
                }
            ),
            "{target:?}: {:?}",
            decision(&report, ROW)
        );
        let output = output.unwrap_or_else(|| panic!("{target:?}: it converts: {report:#?}"));
        assert_eq!(
            holds(&output, target).verdict(),
            Verdict::Conforms,
            "{target:?}"
        );

        let written = String::from_utf8(document_packet(&output)).expect("UTF-8");
        assert!(!written.contains("loose text"), "{target:?}: {written}");
        assert!(!written.contains("CDATA"), "{target:?}: {written}");
        let read = pdf_model::xmp::Xmp::parse(written.as_bytes()).expect("it parses");
        assert_eq!(
            read.items("http://purl.org/dc/elements/1.1/", "subject"),
            Some(["kept".to_owned()].as_slice()),
            "{target:?}: the bag's item crosses"
        );
    }
}
