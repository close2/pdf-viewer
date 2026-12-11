//! A producer's XMP packet whose header carries a NUL as its `begin` value, respelled with U+FEFF.
//!
//! XML 1.0 admits no NUL anywhere in a document (its section 2.2), so the packet is not well-formed
//! and fails ISO 19005-2 section 6.6.2.1 and ISO 19005-4 section 6.7.2.1. The header is a
//! processing instruction, which XML 1.0 section 2.6 hands to the application and ISO 16684-1
//! section 7.2 lets stand wherever RDF/XML allows one, so no property, value or character of the
//! data model is in it. ISO 32000-2 §14.3.2's EXAMPLE writes the value as U+FEFF in UTF-8.

use super::*;

/// The producer's own property, which a fresh packet would lose.
const PRODUCER: &str = "Somebody's exporter";

/// The header this tree's packets carry, and the one the respelled packet has to open with.
const HEADER: &str = "<?xpacket begin=\"\u{feff}\" id=\"W5M0MpCehiHzreSzNTczkc9d\"?>";

/// A packet claiming `claim`, with [`PRODUCER`] beside it, under [`HEADER`].
fn a_claim(claim: &str) -> String {
    format!(
        "{HEADER}\n\
         <x:xmpmeta xmlns:x=\"adobe:ns:meta/\">\n\
         <rdf:RDF xmlns:rdf=\"http://www.w3.org/1999/02/22-rdf-syntax-ns#\">\n\
         <rdf:Description rdf:about=\"\" xmlns:pdf=\"http://ns.adobe.com/pdf/1.3/\" \
         xmlns:pdfaid=\"http://www.aiim.org/pdfa/ns/id/\">\n\
         <pdf:Producer>{PRODUCER}</pdf:Producer>\n\
         {claim}\n\
         </rdf:Description>\n</rdf:RDF>\n</x:xmpmeta>\n<?xpacket end=\"w\"?>"
    )
}

/// `packet` with its header's `begin` value written as one NUL, as `balloon_a1b_jp2k.pdf` writes it.
fn with_a_nul_begin(packet: &str) -> Vec<u8> {
    assert_eq!(packet.matches("begin=\"\u{feff}\"").count(), 1);
    packet
        .replacen("begin=\"\u{feff}\"", "begin=\"\0\"", 1)
        .into_bytes()
}

/// A part 2 or part 4 fixture whose catalog names `packet` as object 6.
fn a_file_whose_packet_is(packet: &[u8], target: Target) -> Vec<u8> {
    let base = match target.part() {
        pdf_archive::Part::Two => Conforming::part_two(),
        pdf_archive::Part::Four => Conforming::default(),
    };
    Conforming {
        metadata: Packet::Unnamed,
        catalog: "/Metadata 6 0 R".to_owned(),
        binary_objects: vec![stream(
            &format!("/Type /Metadata /Subtype /XML /Length {}", packet.len()),
            packet,
        )],
        ..base
    }
    .build()
}

/// The well-formedness row, the one a NUL fails.
const WELL_FORMED: &str = "metadata/xmp-packets-well-formed";

#[test]
fn a_packet_whose_header_begins_with_a_nul_is_carried_with_u_feff_there() {
    // A part 1 claim at part 2 has its identification edited as well; a part 4 claim at part 4
    // has nothing else edited, so the respelling is the whole of what is written there.
    let cases = [
        (
            Target::Two(Level::B),
            "<pdfaid:part>1</pdfaid:part>\n<pdfaid:conformance>B</pdfaid:conformance>",
            "2",
        ),
        (
            Target::Four(Flavour::Plain),
            "<pdfaid:part>4</pdfaid:part>\n<pdfaid:rev>2020</pdfaid:rev>",
            "4",
        ),
    ];
    for (target, claim, part) in cases {
        let producers = a_claim(claim);
        assert_eq!(
            pdf_archive::packet_faults(producers.as_bytes()),
            [],
            "{target}: with U+FEFF as its begin value the packet is well-formed"
        );
        let source = a_file_whose_packet_is(&with_a_nul_begin(&producers), target);
        assert!(
            holds(&source, target)
                .failures()
                .any(|failed| failed.id == WELL_FORMED),
            "{target}: XML 1.0 section 2.2 admits no NUL"
        );

        let (report, output) = convert(&source, target, Authorisations::default());
        assert_eq!(
            decision(&report, WELL_FORMED),
            Decision::Mechanical(Rewrite::PacketHeaderBeginRespelled),
            "{target}: the respelling answers the row and loses nothing, so nothing has to be \
             authorised\n{}",
            conversion(&report).render()
        );
        let output = output.expect("the document converts");
        let held = holds(&output, target);
        assert_eq!(
            held.verdict(),
            Verdict::Conforms,
            "{target}: {}",
            held.render()
        );

        let packet = document_packet(&output);
        let text = std::str::from_utf8(&packet).expect("the written packet is UTF-8");
        assert!(
            text.starts_with(HEADER),
            "{target}: the header's begin value is U+FEFF in UTF-8, the producer's id beside it: \
             {text}"
        );
        let read = pdf_model::xmp::Xmp::parse(&packet).expect("the written packet parses");
        assert_eq!(
            read.text("http://ns.adobe.com/pdf/1.3/", "Producer"),
            Some(PRODUCER),
            "{target}: the producer's property crosses, which a fresh packet would have lost"
        );
        assert_eq!(
            read.text("http://www.aiim.org/pdfa/ns/id/", "part"),
            Some(part),
            "{target}"
        );
    }
}

#[test]
fn a_nul_begin_in_a_packet_the_respelling_leaves_malformed_changes_nothing_the_row_answers() {
    // The root element is never closed, so the packet fails the row with U+FEFF in its header as
    // well: respelling the header would not make it well-formed, and the fresh packet answers the
    // row exactly as it answers the same packet with no NUL in it.
    let target = Target::Two(Level::B);
    let unclosed =
        a_claim("<pdfaid:part>2</pdfaid:part>\n<pdfaid:conformance>B</pdfaid:conformance>")
            .replace("</x:xmpmeta>\n", "");
    let decided = |packet: &[u8]| {
        let source = a_file_whose_packet_is(packet, target);
        assert!(
            holds(&source, target)
                .failures()
                .any(|failed| failed.id == WELL_FORMED)
        );
        let (report, output) = convert(&source, target, Authorisations::default());
        (decision(&report, WELL_FORMED), output.is_some())
    };
    let with_u_feff = decided(unclosed.as_bytes());
    assert!(
        !matches!(with_u_feff.0, Decision::Mechanical(_)),
        "the fresh packet is a loss: {with_u_feff:?}"
    );
    assert_eq!(decided(&with_a_nul_begin(&unclosed)), with_u_feff);
}
