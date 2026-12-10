//! The whole read is whole: no row logs a repair or a cut that [`Examination::read_whole`] did not
//! (ADR 6181, completing ADR 6133).
//!
//! The log is the document's, it only grows, and the rows that read it report what it holds; a
//! report is therefore a function of the file only where every read any row makes was made by the
//! whole read first. ADR 6133 made that true for the two reads it found and said nothing held it
//! for a row written later. This module holds it: on a fresh document the whole read runs alone
//! and the log is kept, then every row of every target is judged one at a time through the same
//! [`crate::judge`] a report uses — the exemption's walk and second predicate included where a
//! report would take them — and a row after which the log holds anything more is named, with
//! the classes and bounds it added.
//!
//! A unit test rather than one under `tests/` because it judges a row the way [`crate::check`]
//! does, by the crate's own private `judge`, and a public door made for a test would be API
//! nothing else calls.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use pdf_syntax::{Document, Site};

use crate::{Examination, Requirement, Target, judge, table};

/// Everything the log holds: the sites kept, by class and site, the cuts, and the counts each
/// class and bound has past the sites it keeps.
#[derive(Debug, PartialEq, Eq)]
struct Log {
    /// Every repair kept, as its class's name and its site.
    repairs: BTreeSet<(&'static str, Site)>,
    /// Every cut kept, as its bound's name, its site, what it spent and the bound's figure.
    cuts: BTreeSet<(&'static str, Site, u64, u64)>,
    /// Each class's and each bound's recordings past the sites the log keeps, where any.
    beyond: BTreeSet<(&'static str, u64)>,
}

impl Log {
    /// The document's log as it stands.
    fn of(document: &Document) -> Self {
        let repairs: BTreeSet<_> = document
            .repairs()
            .iter()
            .map(|repair| (repair.class.name, repair.at))
            .collect();
        let cuts: BTreeSet<_> = document
            .cuts()
            .iter()
            .map(|cut| (cut.bound.name, cut.at, cut.spent, cut.limit))
            .collect();
        let classes = repairs.iter().map(|(name, _)| *name);
        let bounds = cuts.iter().map(|(name, ..)| *name);
        let beyond = classes
            .map(|name| (name, document.repairs_beyond_the_log(name)))
            .chain(bounds.map(|name| (name, document.cuts_beyond_the_log(name))))
            .filter(|(_, count)| *count > 0)
            .collect();
        Self {
            repairs,
            cuts,
            beyond,
        }
    }

    /// The names of the classes and bounds `self` holds more of than `before` does.
    fn added_to(&self, before: &Self) -> BTreeSet<&'static str> {
        let repairs = self
            .repairs
            .difference(&before.repairs)
            .map(|(name, _)| *name);
        let cuts = self.cuts.difference(&before.cuts).map(|(name, ..)| *name);
        let beyond = self
            .beyond
            .difference(&before.beyond)
            .map(|(name, _)| *name);
        repairs.chain(cuts).chain(beyond).collect()
    }
}

/// A row after which the log held what the whole read had not logged.
#[derive(Debug, PartialEq, Eq)]
struct Unread {
    /// The row's identifier, or `whole read` where a later target's whole read added to it.
    row: &'static str,
    /// The target the row was judged at.
    target: Target,
    /// The repair classes and cut bounds it added.
    classes: BTreeSet<&'static str>,
}

/// Judges every row `rows` gives for each target, one at a time, on `document` after the whole
/// read ran alone on it, and names each row after which the log held more.
fn unread_by_the_whole_read(
    document: &Document,
    rows: impl Fn(Target) -> Vec<&'static Requirement>,
) -> Vec<Unread> {
    Examination::new(document, Target::ALL[0]).read_whole();
    let mut whole = Log::of(document);
    let mut unread = Vec::new();
    let mut note = |row, target, whole: &mut Log| {
        let now = Log::of(document);
        if now != *whole {
            let classes = now.added_to(whole);
            unread.push(Unread {
                row,
                target,
                classes,
            });
            *whole = now;
        }
    };
    for target in Target::ALL {
        let examination = Examination::new(document, target);
        examination.read_whole();
        note("whole read", target, &mut whole);
        for row in rows(target) {
            let _ = judge(&examination, row);
            note(row.id, target, &mut whole);
        }
    }
    unread
}

/// Every row each target binds: what [`crate::check`] judges.
fn every_row(target: Target) -> Vec<&'static Requirement> {
    table::binding(target).collect()
}

/// Every `.pdf` under `root`, symbolic links followed, in path order, each directory entered
/// once: a link may name a directory the walk is already inside (a checkout of the veraPDF
/// corpus has held one naming its own root), so a directory is known by its canonical path.
fn pdfs_under(root: &Path, entered: &mut BTreeSet<PathBuf>, into: &mut Vec<PathBuf>) {
    let Ok(canonical) = std::fs::canonicalize(root) else {
        return;
    };
    if !entered.insert(canonical) {
        return;
    }
    let Ok(entries) = std::fs::read_dir(root) else {
        return;
    };
    let mut entries: Vec<PathBuf> = entries.filter_map(Result::ok).map(|e| e.path()).collect();
    entries.sort();
    for path in entries {
        if path.is_dir() {
            pdfs_under(&path, entered, into);
        } else if path
            .extension()
            .is_some_and(|extension| extension.eq_ignore_ascii_case("pdf"))
        {
            into.push(path);
        }
    }
}

/// Runs the check over each file and returns every file's rows that read past the whole read,
/// as lines naming the file, the target, the row and the classes.
fn unread_over(files: &[PathBuf]) -> Vec<String> {
    let mut lines = Vec::new();
    for path in files {
        let Ok(bytes) = std::fs::read(path) else {
            continue;
        };
        // A file this reader does not open has no report, so no row reads its log.
        let Ok(document) = Document::open(bytes) else {
            continue;
        };
        for found in unread_by_the_whole_read(&document, every_row) {
            lines.push(format!(
                "{}: {} at {}: {:?}",
                path.display(),
                found.row,
                found.target,
                found.classes
            ));
        }
    }
    lines
}

/// The workspace's root, from this crate's manifest.
fn workspace() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

#[cfg(test)]
mod tests {
    #![expect(
        clippy::arithmetic_side_effects,
        clippy::print_stdout,
        reason = "test code: fixtures are built here, and the corpus run prints what it read"
    )]

    use std::collections::BTreeSet;
    use std::fmt::Write as _;

    use pdf_syntax::{Document, Object, Site};

    use super::{Unread, every_row, pdfs_under, unread_by_the_whole_read, unread_over, workspace};
    use crate::{Applies, Check, Clauses, Examination, Findings, Requirement, Target};

    /// A whole file from object bodies, numbered from 1, with a cross-reference table that
    /// names the first `listed` of them and declares one entry more than it lists, and a trailer
    /// carrying `extra` beside `/Root`.
    fn file(objects: &[&str], listed: usize, extra: &str) -> Vec<u8> {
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
            "trailer\n<< /Size {} /Root 1 0 R {extra} >>\nstartxref\n{xref}\n%%EOF\n",
            objects.len() + 1
        );
        bytes.extend_from_slice(table.as_bytes());
        bytes
    }

    /// The two reads ADR 6133 added to the whole read, and a document information dictionary
    /// whose title does not decode, in one file.
    fn fixture() -> Document {
        let objects = [
            "<< /Type /Catalog /Pages 2 0 R /Outlines 4 0 R /Metadata 7 0 R >>",
            "<< /Type /Pages /Kids [3 0 R] /Count 1 >>",
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 10 10] >>",
            "<< /Type /Outlines /First 5 0 R /Last 5 0 R /Count 1 >>",
            "<< /Title <FEFF00> /Parent 4 0 R /Dest [3 0 R /Fit] >>",
            "<< /Title <FEFF00> >>",
            "<< /Type /Metadata /Subtype /XML /Length 0 >>\nstream\n\nendstream",
        ];
        Document::open(file(&objects, 6, "/Info 6 0 R")).expect("the fixture opens")
    }

    /// A row no table holds: it decodes the document information dictionary's `/Title` as a
    /// text string (ISO 32000-2 §7.9.2.2, Table 46), a read the whole read does not make.
    fn reads_the_info_title(examination: &Examination<'_>, _: &mut Findings) {
        let document = examination.document;
        let Some(id) = document
            .trailer()
            .get("Info")
            .and_then(Object::as_reference)
        else {
            return;
        };
        if let Object::Dictionary(info) = document.get(id)
            && let Some(title) = info.get("Title").and_then(Object::as_string)
        {
            let _ = document.text_string(title, Site::Object(id));
        }
    }

    /// The planted row.
    static PLANTED: Requirement = Requirement {
        id: "planted/info-title-decoded",
        asks: "A row that reads what the whole read does not.",
        clauses: Clauses::both("6.1.3", "6.1.3"),
        applies: Applies::Always,
        check: Check::Implemented(reads_the_info_title),
    };

    /// On the table's own rows the whole read logs everything any row of any target logs.
    #[test]
    fn no_row_logs_what_the_whole_read_did_not() {
        assert_eq!(unread_by_the_whole_read(&fixture(), every_row), []);
    }

    /// The instrument, shown failing: a row that decodes a text string the whole read never
    /// reads is named, at the first target, with the class it logged, and only there — the
    /// repair is the log's from then on.
    #[test]
    fn a_row_reading_what_the_whole_read_did_not_is_named_with_its_class() {
        let planted = |target| {
            let mut rows = every_row(target);
            rows.push(&PLANTED);
            rows
        };
        assert_eq!(
            unread_by_the_whole_read(&fixture(), planted),
            [Unread {
                row: PLANTED.id,
                target: Target::ALL[0],
                classes: ["syntax/text-string-undecodable"].into(),
            }]
        );
    }

    /// Every PDF the workspace's own tests carry.
    #[test]
    fn no_row_logs_what_the_whole_read_did_not_over_the_workspace_fixtures() {
        let mut files = Vec::new();
        for entry in std::fs::read_dir(workspace().join("crates")).expect("the crates directory") {
            let tests = entry.expect("a crate").path().join("tests");
            pdfs_under(&tests, &mut BTreeSet::new(), &mut files);
        }
        assert!(!files.is_empty(), "no fixture found");
        let unread = unread_over(&files);
        assert!(unread.is_empty(), "{}", unread.join("\n"));
    }

    /// One file in sixteen of both corpora — the veraPDF corpus, and the files of real
    /// producers under `doc/corpora` and pdf.js's tests — in path order, so the sample is the
    /// same every run.
    ///
    /// ```sh
    /// cargo test -p pdf-archive --lib whole_read -- --ignored --nocapture
    /// ```
    #[test]
    #[ignore = "needs doc/veraPDF-corpus, doc/corpora and doc/pdf.js, which are not part of a checkout"]
    fn no_row_logs_what_the_whole_read_did_not_over_a_sample_of_both_corpora() {
        let mut files = Vec::new();
        for root in ["doc/veraPDF-corpus", "doc/corpora", "doc/pdf.js/test/pdfs"] {
            let root = workspace().join(root);
            assert!(root.is_dir(), "{} is not there", root.display());
            let mut under = Vec::new();
            pdfs_under(&root, &mut BTreeSet::new(), &mut under);
            files.extend(under.into_iter().step_by(16));
        }
        println!("{} files", files.len());
        let unread = unread_over(&files);
        assert!(unread.is_empty(), "{}", unread.join("\n"));
    }
}
