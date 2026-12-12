//! Discriminating tests for the §7.3 examples and the numeric writer spelling.

use std::fmt::Write as _;

use pdf_syntax::object::{Name, Object, ObjectId};
use pdf_syntax::{Document, Parser, write};

#[expect(
    clippy::expect_used,
    reason = "this helper must surface an invalid specification example rather than pass silently"
)]
fn parsed(source: &[u8]) -> Object {
    Parser::new(source)
        .parse_object()
        .expect("the clause example is a PDF object")
}

#[test]
fn numeric_examples_are_read_as_the_stated_integer_and_real_values() {
    for (source, expected) in [
        (&b"123"[..], Object::Integer(123)),
        (b"43445", Object::Integer(43445)),
        (b"+17", Object::Integer(17)),
        (b"-98", Object::Integer(-98)),
        (b"0", Object::Integer(0)),
        (b"34.5", Object::Real(34.5)),
        (b"-3.62", Object::Real(-3.62)),
        (b"+123.6", Object::Real(123.6)),
        (b"4.", Object::Real(4.0)),
        (b"-.002", Object::Real(-0.002)),
    ] {
        assert_eq!(
            parsed(source),
            expected,
            "{}",
            String::from_utf8_lossy(source)
        );
    }
}

#[test]
#[expect(
    clippy::approx_constant,
    reason = "3.14 is the exact real value printed in §7.3.6 EXAMPLE"
)]
fn heterogeneous_array_example_preserves_order_and_types() {
    assert_eq!(
        parsed(b"[549 3.14 false (Ralph) /SomeName]"),
        Object::Array(
            vec![
                Object::Integer(549),
                Object::Real(3.14),
                Object::Boolean(false),
                Object::String(b"Ralph".to_vec().into()),
                Object::Name(Name::new(b"SomeName".to_vec())),
            ]
            .into()
        ),
    );
}

#[test]
fn nested_dictionary_example_preserves_its_entries() {
    let parsed = parsed(b"<</Type /Example /Subtype /DictionaryExample /Version 0.01 /IntegerItem 12 /StringItem (a string) /Subdictionary << /Item1 0.4 /Item2 true /LastItem (not !) /VeryLastItem (OK) >> >>");
    let Object::Dictionary(outer) = parsed else {
        panic!("the example is a dictionary");
    };
    assert_eq!(
        outer
            .get("Type")
            .and_then(Object::as_name)
            .and_then(Name::as_str),
        Some("Example")
    );
    assert_eq!(
        outer
            .get("Subtype")
            .and_then(Object::as_name)
            .and_then(Name::as_str),
        Some("DictionaryExample")
    );
    assert_eq!(outer.get("Version"), Some(&Object::Real(0.01)));
    assert_eq!(outer.get("IntegerItem"), Some(&Object::Integer(12)));
    assert_eq!(
        outer.get("StringItem"),
        Some(&Object::String(b"a string".to_vec().into()))
    );
    let Object::Dictionary(inner) = outer.get("Subdictionary").expect("the nested dictionary")
    else {
        panic!("Subdictionary is a dictionary");
    };
    assert_eq!(inner.get("Item1"), Some(&Object::Real(0.4)));
    assert_eq!(inner.get("Item2"), Some(&Object::Boolean(true)));
    assert_eq!(
        inner.get("LastItem"),
        Some(&Object::String(b"not !".to_vec().into()))
    );
    assert_eq!(
        inner.get("VeryLastItem"),
        Some(&Object::String(b"OK".to_vec().into()))
    );
}

#[test]
fn indirect_object_definition_example_is_parsed_with_its_identifier() {
    let (id, value) = Parser::new(b"12 0 obj (Brillig) endobj")
        .parse_indirect_object()
        .expect("the indirect-object example is valid");
    assert_eq!(id, ObjectId::new(12, 0));
    assert_eq!(value, Object::String(b"Brillig".to_vec().into()));
}

/// §7.3.3: "A real value shall be written as one or more decimal digits with an optional sign and
/// a leading, trailing, or embedded PERIOD (2Eh) (decimal point)" — no spelling for an infinity or
/// a NaN, so the writer refuses one, nested or not, and names it (ADR 6925).
#[test]
fn real_writer_refuses_a_value_section_7_3_3_cannot_spell() {
    for value in [f64::INFINITY, f64::NEG_INFINITY, f64::NAN] {
        let nested = Object::Array(vec![Object::Real(1.5), Object::Real(value)].into());
        for object in [Object::Real(value), nested] {
            let mut bytes = Vec::new();
            assert_eq!(
                write::object(&object, &mut bytes),
                Err(write::NonFinite { value }),
                "{object:?}"
            );
        }
    }
}

#[test]
fn real_writer_uses_fixed_decimal_and_round_trips_extreme_values() {
    for value in [f64::MAX, 6.02e23, 1e-21, -1e-21] {
        let mut bytes = Vec::new();
        write::object(&Object::Real(value), &mut bytes).expect("every value here is finite");
        assert!(
            !bytes.iter().any(|byte| matches!(byte, b'e' | b'E' | b'#')),
            "a PDF real must not use exponent or radix notation: {}",
            String::from_utf8_lossy(&bytes)
        );
        let parsed = Parser::new(&bytes)
            .parse_object()
            .expect("writer emitted a PDF number");
        assert_eq!(
            parsed,
            Object::Real(value),
            "the written decimal preserves the represented value"
        );
    }
}

#[expect(
    clippy::expect_used,
    reason = "the valid PDF fixture must fail loudly if its page tree cannot be opened"
)]
fn valid_one_page_document() -> Document {
    let mut pdf = String::from("%PDF-1.7\n");
    let mut offsets = Vec::new();
    for body in [
        "<< /Type /Catalog /Pages 2 0 R /Probe 4 1 R >>",
        "<< /Type /Pages /Kids [3 0 R] /Count 1 >>",
        "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 10 10] /Resources <<>> >>",
        "42",
    ] {
        offsets.push(pdf.len());
        let number = offsets.len();
        let _ = writeln!(pdf, "{number} 0 obj\n{body}\nendobj");
    }
    let xref = pdf.len();
    pdf.push_str("xref\n0 5\n0000000000 65535 f \n");
    for offset in offsets {
        let _ = writeln!(pdf, "{offset:010} 00000 n ");
    }
    let _ = write!(
        pdf,
        "trailer\n<< /Size 5 /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n"
    );

    let document = Document::open(pdf.into_bytes()).expect("the xref and page objects are valid");
    assert!(!document.was_recovered());
    let catalog = document
        .catalog()
        .expect("the catalog and page tree are defined");
    assert_eq!(
        catalog
            .get("Type")
            .and_then(Object::as_name)
            .and_then(Name::as_str),
        Some("Catalog")
    );
    document
}

#[test]
fn a_cold_wrong_generation_reference_is_undefined() {
    let document = valid_one_page_document();
    // This is the first lookup of object 4: the reference names (4, 1), while the file
    // defines (4, 0). Capture both results before asserting so the valid-generation control
    // still runs even when the cold wrong-generation route is defective.
    let undefined = document.get(ObjectId::new(4, 1));
    let defined = document.get(ObjectId::new(4, 0));
    assert_eq!(
        defined,
        Object::Integer(42),
        "the existing generation-0 object is the positive control"
    );
    assert_eq!(
        undefined,
        Object::Null,
        "generation 1 is undefined although generation 0 exists"
    );
}

#[test]
fn a_warm_wrong_generation_reference_is_undefined() {
    let document = valid_one_page_document();
    let defined = document.get(ObjectId::new(4, 0));
    let catalog = document.catalog().expect("the catalog is defined");
    let reference = catalog.get("Probe").expect("the fixture states 4 1 R");
    assert_eq!(reference, &Object::Reference(ObjectId::new(4, 1)));
    let undefined = document.resolve(reference);
    assert_eq!(
        defined,
        Object::Integer(42),
        "the existing generation-0 object is the positive control"
    );
    assert_eq!(
        undefined,
        Object::Null,
        "the generation-0 cache entry must not satisfy a generation-1 lookup"
    );
}

/// ISO 32000-2 §7.3.8.2: `/Length` is "\[t]he number of bytes from the beginning of the line
/// following the keyword stream to the last byte, just before the keyword endstream". A stream
/// read where §7.3.8.1 forbids it — as a dictionary's value — and written back as that value
/// states the count of the bytes written, not the one it was read with (ADR 3690).
#[test]
fn a_stream_nested_in_a_value_is_written_with_the_length_of_its_data() {
    let source = b"<< /Inner << /Length 3 >>\nstream\nabcdefgh\nendstream >>";
    let mut parser = Parser::new(source);
    let read = parser.parse_object();
    assert!(
        parser
            .repairs()
            .iter()
            .any(|repair| repair.class.name == "syntax/stream-not-indirect"),
        "{:?}",
        parser.repairs()
    );
    let Ok(outer) = read else {
        panic!("the dictionary reads: {read:?}");
    };
    let mut written = Vec::new();
    write::object(&outer, &mut written).expect("every value here is finite");
    let text = String::from_utf8_lossy(&written);
    assert!(text.contains("/Length 8"), "{text}");
    assert!(!text.contains("/Length 3"), "{text}");
}

/// ISO 32000-2 §7.3.10's object header under Errata Collection issue #379's grammar
/// (`PDF-ObjectNumber.ebnf`, `PDF-GenerationNumber.ebnf`): an object number has no sign and no
/// leading zero, and a generation number is `0` or has none either. A header outside it is read
/// and logged (ADR 3689); the same numbers spelled in the grammar are not.
#[test]
fn an_object_header_outside_the_amended_grammar_is_read_and_logged() {
    for (source, logged) in [
        (&b"+7 0 obj\nnull\nendobj"[..], true),
        (b"07 0 obj\nnull\nendobj", true),
        (b"7 00 obj\nnull\nendobj", true),
        (b"0 0 obj\nnull\nendobj", true),
        (b"7 0 obj\nnull\nendobj", false),
        (b"70 10 obj\nnull\nendobj", false),
    ] {
        let mut parser = Parser::new(source);
        let read = parser.parse_indirect_object();
        assert!(read.is_ok(), "{read:?}");
        let found = parser
            .repairs()
            .iter()
            .any(|repair| repair.class.name == "syntax/object-number-spelling");
        assert_eq!(found, logged, "{}", String::from_utf8_lossy(source));
    }
}

/// References in the grammar, with numbers of more than one digit, read without a repair.
#[test]
fn references_spelled_in_the_amended_grammar_read_without_a_repair() {
    let mut parser = Parser::new(b"[10 0 R 1 20 R 305 65535 R]");
    let read = parser.parse_object();
    assert_eq!(
        read.ok(),
        Some(Object::Array(
            vec![
                Object::Reference(ObjectId::new(10, 0)),
                Object::Reference(ObjectId::new(1, 20)),
                Object::Reference(ObjectId::new(305, 65535)),
            ]
            .into()
        ))
    );
    assert!(parser.repairs().is_empty(), "{:?}", parser.repairs());
}

/// ISO 32000-2 §7.3.1: "PDF syntax includes nine basic types of objects: boolean values,
/// integers, real numbers, strings, names, arrays, dictionaries, streams, and the null
/// object." Each spelling reads as its own type, so integer and real stay two of the nine
/// (§7.3.3's division), and a reference is the labelling the clause's next paragraph names
/// (§7.3.10) rather than a tenth basic type.
#[test]
fn the_nine_basic_types_each_read_as_their_own_type() {
    let direct: [(&[u8], &str); 8] = [
        (b"true", "boolean"),
        (b"1", "integer"),
        (b"1.0", "real"),
        (b"(1)", "string"),
        (b"/One", "name"),
        (b"[1]", "array"),
        (b"<< /One 1 >>", "dictionary"),
        (b"null", "null"),
    ];
    for (source, expected) in direct {
        assert_eq!(parsed(source).type_name(), expected, "{source:?}");
    }
    let (_, stream) = Parser::new(b"1 0 obj << /Length 1 >> stream\nx\nendstream endobj")
        .parse_indirect_object()
        .expect("an indirect stream object");
    assert_eq!(stream.type_name(), "stream");
    assert_eq!(parsed(b"1 0 R").type_name(), "reference");
}

/// ISO 32000-2 §7.2.1: "A PDF file is represented as a sequence of 8-bit bytes, some of which
/// are interpreted as character codes in the ASCII character set and some of which are treated
/// as arbitrary binary data depending upon the context." A string and a name are read as the
/// bytes they hold, so neither is decoded to text on the way in: bytes that are not UTF-8 come
/// through unchanged, and only asking for the name as text says it is none.
#[test]
fn a_string_and_a_name_keep_bytes_that_are_not_text() {
    assert_eq!(
        parsed(br"(\377\200)"),
        Object::String(vec![0xFF, 0x80].into())
    );
    let Object::Name(name) = parsed(b"/A#FF") else {
        panic!("/A#FF is a name");
    };
    assert_eq!(name.as_bytes(), [b'A', 0xFF]);
    assert_eq!(name.as_str(), None);
}
