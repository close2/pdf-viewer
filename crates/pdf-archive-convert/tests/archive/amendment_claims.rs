//! A source's amendment or corrigendum identifier, and the claim a conversion writes beside it
//! (`doc/adr/6725`).
//!
//! ISO 19005-2 section 6.6.4 has `pdfaid:amd` and `pdfaid:corr` name the amendment or corrigendum
//! that defines the version of the part a file conforms to, and ISO 19005-4 section 6.7.3's Table 2
//! states neither. A conversion whose output claims another part or another level writes a claim of
//! its own, checked against the part as this validator reads it, so the source's identifiers name a
//! version nobody checked the output against and do not cross. A conversion whose source already
//! makes the target's claim writes no claim, and the producer's identifiers stay as written.

use super::*;

/// The two properties, each with its value, one source per property.
const IDENTIFIERS: [(&str, &str); 2] = [("amd", "2026:1"), ("corr", "2027:1")];

/// A packet claiming `claim` (part, then conformance or revision) and stating `property`.
fn claiming(claim: &str, (property, value): (&str, &str)) -> String {
    format!(
        "<?xpacket begin=\"\u{feff}\" id=\"W5M0MpCehiHzreSzNTczkc9d\"?>\n\
         <x:xmpmeta xmlns:x=\"adobe:ns:meta/\">\n\
         <rdf:RDF xmlns:rdf=\"http://www.w3.org/1999/02/22-rdf-syntax-ns#\">\n\
         <rdf:Description rdf:about=\"\" xmlns:pdfaid=\"http://www.aiim.org/pdfa/ns/id/\">\n\
         {claim}\n<pdfaid:{property}>{value}</pdfaid:{property}>\n\
         </rdf:Description>\n</rdf:RDF>\n</x:xmpmeta>\n<?xpacket end=\"w\"?>"
    )
}

/// A conforming PDF/A-2b source whose claim states `identifier`.
fn a_part_two_source(identifier: (&str, &str)) -> Vec<u8> {
    Conforming {
        metadata: Packet::Stated(claiming(
            "<pdfaid:part>2</pdfaid:part>\n<pdfaid:conformance>B</pdfaid:conformance>",
            identifier,
        )),
        ..Conforming::part_two()
    }
    .build()
}

/// The identification properties the output's packet states, by local name, with their values.
fn identification_of(output: &[u8]) -> Vec<(String, String)> {
    let held = Document::open(output.to_vec()).expect("the output opens");
    let packet = the_packet_of(&held);
    let mut found = Vec::new();
    let mut rest = packet.as_str();
    while let Some((_, after)) = rest.split_once("<pdfaid:") {
        let Some((local, value)) = after.split_once('>') else {
            break;
        };
        let Some((value, after)) = value.split_once("</pdfaid:") else {
            break;
        };
        found.push((local.to_owned(), value.to_owned()));
        rest = after;
    }
    found.sort();
    found
}

/// The output, written out for veraPDF, the second reader of every archive fixture's output.
fn keep_for_verapdf(name: &str, output: &[u8]) {
    if let Some(directory) = std::env::var_os("PDF_ARCHIVE_ARTIFACTS") {
        std::fs::write(std::path::Path::new(&directory).join(name), output)
            .expect("the artifact is written");
    }
}

fn pairs(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
    let mut out: Vec<_> = pairs
        .iter()
        .map(|(local, value)| ((*local).to_owned(), (*value).to_owned()))
        .collect();
    out.sort();
    out
}

#[test]
fn a_sources_identifier_crosses_where_the_source_already_makes_the_targets_claim() {
    for identifier in IDENTIFIERS {
        let source = a_part_two_source(identifier);
        let before = holds(&source, Target::Two(Level::B));
        assert_eq!(before.verdict(), Verdict::Conforms, "{}", before.render());
        let (report, output) = to_part_two(&source);
        assert!(
            conversion(&report).decided.is_empty(),
            "{:?}",
            conversion(&report).decided
        );
        let output = output.expect("a conforming document still gets a file");
        let held = holds(&output, Target::Two(Level::B));
        assert_eq!(held.verdict(), Verdict::Conforms, "{}", held.render());
        assert_eq!(
            identification_of(&output),
            pairs(&[("part", "2"), ("conformance", "B"), identifier]),
            "the producer's claim is the output's, as its producer wrote it"
        );
        keep_for_verapdf(&format!("amendment-kept-2b-{}.pdf", identifier.0), &output);
    }
}

/// The packet edited for a record alone keeps the claim: the history entry a header rewrite
/// owes is appended to the producer's packet, and no identification requirement failed.
#[test]
fn a_record_appended_to_the_packet_does_not_restate_the_claim() {
    for identifier in IDENTIFIERS {
        let mut source = a_part_two_source(identifier);
        source.splice(..8, b"%P\xB5F-1.4".iter().copied());
        let (report, output) = to_part_two(&source);
        assert_eq!(
            decision(&report, "file-structure/file-header"),
            Decision::Mechanical(Rewrite::FileHeader)
        );
        let output = output.unwrap_or_else(|| panic!("{}", conversion(&report).render()));
        let held = holds(&output, Target::Two(Level::B));
        assert_eq!(held.verdict(), Verdict::Conforms, "{}", held.render());
        assert!(
            conversion(&report).recorded.is_some(),
            "the fixture is one whose packet takes a record"
        );
        assert_eq!(
            identification_of(&output),
            pairs(&[("part", "2"), ("conformance", "B"), identifier])
        );
    }
}

#[test]
fn a_claim_of_another_part_states_no_identifier_of_the_sources_part() {
    for identifier in IDENTIFIERS {
        let (report, output) = to_part_four(&a_part_two_source(identifier));
        assert!(
            matches!(
                decision(&report, "metadata/identification-part-number-four"),
                Decision::Mechanical(Rewrite::IdentificationSchema)
                    | Decision::Stated {
                        rewrite: Rewrite::IdentificationSchema,
                        ..
                    }
            ),
            "{:?}",
            decision(&report, "metadata/identification-part-number-four")
        );
        let output = output.unwrap_or_else(|| panic!("{}", conversion(&report).render()));
        let held = holds(&output, Target::Four(Flavour::Plain));
        assert_eq!(held.verdict(), Verdict::Conforms, "{}", held.render());
        assert_eq!(
            identification_of(&output),
            pairs(&[("part", "4"), ("rev", "2020")]),
            "ISO 19005-4 section 6.7.3's Table 2 states no amd or corr"
        );
        keep_for_verapdf(
            &format!("amendment-dropped-4-{}.pdf", identifier.0),
            &output,
        );
    }
}

#[test]
fn a_claim_of_another_level_states_no_identifier_the_conversion_did_not_check_against() {
    for identifier in IDENTIFIERS {
        let source = a_part_two_source(identifier);
        let (report, output) = convert(&source, Target::Two(Level::U), Authorisations::default());
        let output = output.unwrap_or_else(|| panic!("{}", conversion(&report).render()));
        let held = holds(&output, Target::Two(Level::U));
        assert_eq!(held.verdict(), Verdict::Conforms, "{}", held.render());
        assert_eq!(
            identification_of(&output),
            pairs(&[("part", "2"), ("conformance", "U")])
        );
        keep_for_verapdf(
            &format!("amendment-dropped-2u-{}.pdf", identifier.0),
            &output,
        );
    }
}

/// A part 4 source stating either property, written at part 2: the claim is the conversion's, and
/// the property names no version of either part this conversion checked against.
#[test]
fn a_part_four_sources_identifier_does_not_cross_into_a_part_two_claim() {
    for identifier in IDENTIFIERS {
        let source = Conforming {
            metadata: Packet::Stated(claiming(
                "<pdfaid:part>4</pdfaid:part>\n<pdfaid:rev>2020</pdfaid:rev>",
                identifier,
            )),
            ..Conforming::default()
        }
        .build();
        let before = holds(&source, Target::Four(Flavour::Plain));
        assert_eq!(before.verdict(), Verdict::Conforms, "{}", before.render());
        let (report, output) = to_part_two(&source);
        let output = output.unwrap_or_else(|| panic!("{}", conversion(&report).render()));
        let held = holds(&output, Target::Two(Level::B));
        assert_eq!(held.verdict(), Verdict::Conforms, "{}", held.render());
        assert_eq!(
            identification_of(&output),
            pairs(&[("part", "2"), ("conformance", "B")])
        );
        keep_for_verapdf(
            &format!("amendment-dropped-2b-{}.pdf", identifier.0),
            &output,
        );
    }
}
