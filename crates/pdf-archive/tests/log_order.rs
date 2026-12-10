//! A report is a function of the file, never of the order its reads happened in (ADR 6133).
//!
//! The reader logs a repair when a read makes it, the log is the document's and only grows, and
//! the rows that read it report what it holds. Two ways that made a report depend on the
//! schedule of the reads rather than on the bytes: the log kept a bounded number of sites a class
//! in arrival order, and some rows read what the whole read did not, so what a log-reading row
//! saw depended on whether those rows — of this examination or an earlier one — had run.

#![expect(
    clippy::expect_used,
    clippy::arithmetic_side_effects,
    reason = "test code: fixtures are small, built here, and a fixture that cannot open should fail loudly"
)]

use std::fmt::Write as _;

use pdf_archive::{Target, check};
use pdf_syntax::repair::{DUPLICATE_KEY, SITES_KEPT_PER_CLASS};
use pdf_syntax::{Document, Site};

/// A one-page file with an exact cross-reference table, on which this reader repairs nothing.
const FILE: &[u8] = b"%PDF-1.7\n1 0 obj\n<< /Type /Catalog /Pages 2 0 R >>\nendobj\n\
2 0 obj\n<< /Type /Pages /Kids [3 0 R] /Count 1 >>\nendobj\n\
3 0 obj\n<< /Type /Page /Parent 2 0 R /MediaBox [0 0 10 10] >>\nendobj\n";

/// The file opened, with `offsets` logged as duplicate keys in the order given: the reads of
/// two rows that each repair half the sites, run in one order or the other.
fn logged(offsets: impl Iterator<Item = usize>) -> Document {
    let mut bytes = FILE.to_vec();
    let xref = bytes.len();
    let positions = [9, 58, 115];
    let mut table = String::from("xref\n0 4\n0000000000 65535 f \n");
    for position in positions {
        let _ = writeln!(table, "{position:010} 00000 n ");
    }
    let _ = write!(
        table,
        "trailer\n<< /Size 4 /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n"
    );
    bytes.extend_from_slice(table.as_bytes());
    let document = Document::open(bytes).expect("the fixture opens");
    for offset in offsets {
        document.record_repair(&DUPLICATE_KEY, Site::Offset(offset));
    }
    document
}

/// Twice the log's bound of one class, logged first-half-first and second-half-first, gives one
/// report at every target.
#[test]
fn the_report_is_the_same_whichever_read_logged_first() {
    let sites = 2 * SITES_KEPT_PER_CLASS;
    let forwards = logged(0..sites);
    let backwards = logged((0..sites).rev());
    for target in Target::ALL {
        assert_eq!(
            check(&forwards, target),
            check(&backwards, target),
            "{target:?}"
        );
    }
}

/// A whole file from object bodies, numbered from 1, with a cross-reference table that names
/// the first `listed` of them and declares one entry more than it lists, so that the next object
/// is found by its own header when a reference asks for it (ADR 0789).
fn file_listing(objects: &[&str], listed: usize) -> Vec<u8> {
    let mut bytes = b"%PDF-1.7\n".to_vec();
    let mut offsets = Vec::new();
    for (index, body) in objects.iter().enumerate() {
        offsets.push(bytes.len());
        bytes.extend_from_slice(format!("{} 0 obj\n{body}\nendobj\n", index + 1).as_bytes());
    }
    let xref = bytes.len();
    let mut table = format!("xref\n0 {}\n0000000000 65535 f \n", listed + 2);
    for offset in offsets.iter().take(listed) {
        let _ = writeln!(table, "{offset:010} 00000 n ");
    }
    let _ = write!(
        table,
        "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n",
        objects.len() + 1
    );
    bytes.extend_from_slice(table.as_bytes());
    bytes
}

/// Asserts that each target's report on a fresh reading of `bytes` is the report it gets after
/// every other target was examined on the same document, in either order.
fn same_report_whatever_ran_before(bytes: &[u8]) {
    let open = || Document::open(bytes.to_vec()).expect("the fixture opens");
    let alone: Vec<_> = Target::ALL
        .iter()
        .map(|&target| check(&open(), target))
        .collect();
    let forwards = open();
    let after_the_rest: Vec<_> = Target::ALL
        .iter()
        .map(|&target| check(&forwards, target))
        .collect();
    let backwards = open();
    let mut before_the_rest: Vec<_> = Target::ALL
        .iter()
        .rev()
        .map(|&target| check(&backwards, target))
        .collect();
    before_the_rest.reverse();
    for (index, target) in Target::ALL.iter().enumerate() {
        assert_eq!(alone[index], after_the_rest[index], "{target:?}, forwards");
        assert_eq!(
            alone[index], before_the_rest[index],
            "{target:?}, backwards"
        );
    }
}

/// ISO 32000-2 §7.9.2.2: an outline item's `/Title` that is not a decodable text string is a
/// repair the action rows' reading of the outline logs, so the whole read reads the outline.
#[test]
fn an_undecodable_outline_title_is_reported_whichever_row_read_it_first() {
    let objects = [
        "<< /Type /Catalog /Pages 2 0 R /Outlines 4 0 R >>",
        "<< /Type /Pages /Kids [3 0 R] /Count 1 >>",
        "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 10 10] >>",
        "<< /Type /Outlines /First 5 0 R /Last 5 0 R /Count 1 >>",
        "<< /Title <FEFF00> /Parent 4 0 R /Dest [3 0 R /Fit] >>",
    ];
    same_report_whatever_ran_before(&file_listing(&objects, objects.len()));
}

/// ISO 32000-2 §7.5.4: an object a section declared and did not list is found by its own header
/// when a reference asks for it, and that is a repair whichever row asked.
#[test]
fn an_object_found_by_its_header_is_reported_whichever_row_read_it_first() {
    let objects = [
        "<< /Type /Catalog /Pages 2 0 R /Metadata 4 0 R >>",
        "<< /Type /Pages /Kids [3 0 R] /Count 1 >>",
        "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 10 10] >>",
        "<< /Type /Metadata /Subtype /XML /Length 0 >>\nstream\n\nendstream",
    ];
    same_report_whatever_ran_before(&file_listing(&objects, 3));
}
