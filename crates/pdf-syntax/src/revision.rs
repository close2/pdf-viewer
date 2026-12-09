//! A document as each of its revisions left it, ISO 32000-2 §7.5.6.
//!
//! An incremental update appends its changed objects, a cross-reference section and a trailer to
//! the file and leaves everything before them alone, so every earlier state of the document is
//! still in the bytes and the only thing that decides which one a reader sees is the table it
//! reads them through. [`Document::each_revision`] hands a caller each of those states as a
//! [`Document`] of its own — the walk is `xref`'s, the substitution of the table is the one
//! [`Document::version`] already makes for one entry of the catalog, and nothing here is a second
//! reader of the file's structure (ADR 5581).

use crate::Document;

impl Document {
    /// Hands `each` this document as every revision of the file left it, oldest first.
    ///
    /// Each one is these same bytes read through the cross-reference table the file had at that
    /// revision's `%%EOF`, with that revision's effective trailer — its own section's entries laid
    /// over the ones it inherited, which is what §7.5.6 makes an added trailer state. So the
    /// catalog, the `/Metadata` stream and the `/ID` array each revision stated are read through
    /// the ordinary accessors, and a validator comparing two revisions asks both the same
    /// questions it asks of one.
    ///
    /// The last revision handed over is the one this document already reads. Nothing is handed
    /// over for a file whose cross-reference chain cannot be read at all: the table
    /// `xref::rebuild` recovered by scanning states no revisions, and inventing one would report
    /// this reader's synthesis as something the file said.
    ///
    /// The cost is one walk of the `/Prev` chain, the same work opening the file did, and empty
    /// object caches for each revision; it is a question a caller asks, never one
    /// [`Document::open`] computes.
    pub fn each_revision(&self, mut each: impl FnMut(&Document)) {
        crate::xref::walk_revisions(self.bytes(), self.limits(), |table| {
            each(&self.as_of(table.clone()));
        });
    }
}

#[cfg(test)]
mod tests {
    use std::fmt::Write as _;

    use crate::Document;

    /// A file written once and updated once is handed over twice, oldest first, each revision
    /// with its own trailer's `ID` and its own copy of the object the update replaced.
    #[test]
    fn an_updated_file_is_handed_over_once_per_revision_oldest_first() {
        let mut file = String::from("%PDF-1.7\n");
        let catalog = file.len();
        file.push_str("1 0 obj\n<< /Type /Catalog /Pages 2 0 R /Mark (first) >>\nendobj\n");
        let pages = file.len();
        file.push_str("2 0 obj\n<< /Type /Pages /Kids [] /Count 0 >>\nendobj\n");
        let first = file.len();
        let _ = write!(
            file,
            "xref\n0 3\n0000000000 65535 f \n{catalog:010} 00000 n \n{pages:010} 00000 n \n\
             trailer\n<< /Size 3 /Root 1 0 R /ID [<AA> <BB>] >>\nstartxref\n{first}\n%%EOF\n"
        );
        let replaced = file.len();
        file.push_str("1 0 obj\n<< /Type /Catalog /Pages 2 0 R /Mark (second) >>\nendobj\n");
        let second = file.len();
        let _ = write!(
            file,
            "xref\n0 1\n0000000000 65535 f \n1 1\n{replaced:010} 00000 n \n\
             trailer\n<< /Size 3 /Root 1 0 R /Prev {first} /ID [<AA> <CC>] >>\n\
             startxref\n{second}\n%%EOF\n"
        );
        let document = Document::open(file.into_bytes()).expect("the fixture is a valid PDF");
        let mut seen = Vec::new();
        document.each_revision(|revision| {
            let catalog = revision.catalog().expect("each revision states a catalog");
            let mark = catalog
                .get("Mark")
                .and_then(|mark| mark.as_string().map(<[u8]>::to_vec));
            let changing = revision
                .trailer()
                .get("ID")
                .and_then(|id| id.as_array()?.get(1)?.as_string().map(<[u8]>::to_vec));
            seen.push((mark, changing));
        });
        assert_eq!(
            seen,
            [
                (Some(b"first".to_vec()), Some(vec![0xBB])),
                (Some(b"second".to_vec()), Some(vec![0xCC])),
            ]
        );
    }
}
