//! RFC 0003 section 5.2's sixth verb: an overwrite of an existing `pages/NNNN.pdf` replaces that
//! page with the copied document's pages (A1532, ADR 4231).
//!
//! The claims, each over documents this file builds itself:
//!
//! - **A replacement is one §7.5.6 update.** The file after it begins with the file before it,
//!   byte for byte, and carries exactly one more revision.
//! - **The name says which page, and a new name is still an insertion.** Replacing `0002.pdf`
//!   puts the copied pages where page 2 was; a copy to one past the end, even one asked to
//!   replace, appends, because there is nothing there to replace.
//! - **A name bound by the last listing is the page that listing showed** (A1404), for a
//!   replacement exactly as for a deletion.
//! - **A plain write onto the same name still inserts**, which is what the core's `create` has
//!   always meant; only a caller that says "replace" gets a replacement.

#![expect(
    clippy::expect_used,
    clippy::panic,
    reason = "test code: a fixture that cannot exercise the rule must fail loudly"
)]
#![expect(
    clippy::arithmetic_side_effects,
    reason = "a fixture's object numbers are sums of a handful of small counts"
)]

use std::fmt::Write as _;
use std::sync::Arc;

use pdf_vfs::generation::Backing as _;
use pdf_vfs::layout::Write;
use pdf_vfs::worker::InProcessWorkers;
use pdf_vfs::{Config, MemoryBacking, Vfs};

/// A document of one page per word, each page showing its word in Helvetica.
fn pages_showing(words: &[&str]) -> Vec<u8> {
    let page_of = |index: usize| 4 + 2 * index;
    let mut objects = vec![
        "<< /Type /Catalog /Pages 2 0 R >>".to_owned(),
        format!(
            "<< /Type /Pages /Kids [{}] /Count {} >>",
            (0..words.len())
                .map(|index| format!("{} 0 R", page_of(index)))
                .collect::<Vec<_>>()
                .join(" "),
            words.len()
        ),
        "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>".to_owned(),
    ];
    for (index, word) in words.iter().enumerate() {
        let content = format!("BT /F1 12 Tf 20 100 Td ({word}) Tj ET");
        objects.push(format!(
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 200 200] /Resources << /Font << /F1 3 \
             0 R >> >> /Contents {} 0 R >>",
            page_of(index) + 1
        ));
        objects.push(format!(
            "<< /Length {} >>\nstream\n{content}\nendstream",
            content.len().saturating_add(1)
        ));
    }
    let mut out = b"%PDF-1.7\n".to_vec();
    let mut offsets = Vec::with_capacity(objects.len());
    for (index, object) in objects.iter().enumerate() {
        offsets.push(out.len());
        out.extend_from_slice(
            format!("{} 0 obj\n{object}\nendobj\n", index.saturating_add(1)).as_bytes(),
        );
    }
    let xref_at = out.len();
    let size = objects.len().saturating_add(1);
    let mut table = format!("xref\n0 {size}\n0000000000 65535 f \n");
    for offset in &offsets {
        let _ = writeln!(table, "{offset:010} 00000 n ");
    }
    let _ = write!(
        table,
        "trailer\n<< /Size {size} /Root 1 0 R /ID [<0102> <0304>] >>\nstartxref\n{xref_at}\n%%EOF\n"
    );
    out.extend_from_slice(table.as_bytes());
    out
}

/// A backing the test and the tree both hold.
#[derive(Debug)]
struct Shared(Arc<MemoryBacking>);

impl pdf_vfs::generation::Backing for Shared {
    fn generation(&self) -> std::io::Result<pdf_vfs::generation::Generation> {
        self.0.generation()
    }
    fn bytes(&self) -> std::io::Result<pdf_syntax::FileBytes> {
        self.0.bytes()
    }
    fn describe(&self) -> String {
        self.0.describe()
    }
    fn commit(&self, bytes: &[u8]) -> std::io::Result<()> {
        self.0.commit(bytes)
    }
}

/// A tree over `words`, one page each.
fn mounted(words: &[&str]) -> (Arc<MemoryBacking>, Vfs) {
    let backing = Arc::new(MemoryBacking::new("pages.pdf", pages_showing(words)));
    let vfs = Vfs::new(
        Box::new(Shared(Arc::clone(&backing))),
        Box::new(InProcessWorkers),
        Config::default(),
    );
    (backing, vfs)
}

/// The document on disk now.
fn on_disk(backing: &MemoryBacking) -> Vec<u8> {
    let bytes = backing.bytes().expect("readable");
    bytes.read(0..bytes.len()).into_owned()
}

/// Every page's text, in order, read through the tree.
fn texts(vfs: &Vfs) -> Vec<String> {
    let count = vfs.list("/pages").expect("pages/ lists").len();
    (1..=count)
        .map(|page| {
            let path = format!("/text/{page:04}.txt");
            let bytes = vfs
                .open(&path)
                .unwrap_or_else(|error| panic!("{path}: {error}"))
                .bytes()
                .to_vec();
            String::from_utf8_lossy(&bytes).trim().to_owned()
        })
        .collect()
}

/// How many revisions a file holds, by its `%%EOF` markers.
fn revisions(bytes: &[u8]) -> usize {
    bytes.windows(5).filter(|window| window == b"%%EOF").count()
}

/// Writes `bytes` over `path` as a caller who asked to replace it.
fn replace(vfs: &Vfs, path: &str, bytes: &[u8]) -> pdf_vfs::Committed {
    let id = vfs.create_replacing(path).expect("staged as a replacement");
    vfs.write_at(id, 0, bytes).expect("written");
    let committed = vfs.flush(id).expect("committed");
    assert!(
        vfs.release(id).is_none(),
        "a committed write is not abandoned"
    );
    committed
}

#[test]
fn an_overwrite_of_a_page_replaces_it_in_one_update() {
    let (backing, vfs) = mounted(&["ONE", "TWO", "THREE"]);
    let before = on_disk(&backing);

    let committed = replace(&vfs, "/pages/0002.pdf", &pages_showing(&["NEWA", "NEWB"]));
    assert_eq!(committed.meaning, Write::ReplacePage);
    assert_eq!(committed.pages, 4);

    let after = on_disk(&backing);
    assert_eq!(&after[..before.len()], &before[..], "§7.5.6 appends");
    assert_eq!(revisions(&after), revisions(&before) + 1, "one update");
    assert_eq!(texts(&vfs), ["ONE", "NEWA", "NEWB", "THREE"]);
    // RFC 0003 section 5.3: what stays in the file is said where it is taken out.
    assert!(
        committed
            .warnings
            .iter()
            .any(|detail| detail.contains("§7.5.6")),
        "{:?}",
        committed.warnings
    );
}

#[test]
fn a_new_name_asked_to_be_replaced_is_still_an_append() {
    let (_backing, vfs) = mounted(&["ONE", "TWO"]);
    let committed = replace(&vfs, "/pages/0003.pdf", &pages_showing(&["NEW"]));
    assert_eq!(committed.meaning, Write::InsertPages);
    assert_eq!(texts(&vfs), ["ONE", "TWO", "NEW"]);
}

#[test]
fn a_plain_write_onto_a_page_still_inserts() {
    let (_backing, vfs) = mounted(&["ONE", "TWO"]);
    let committed = vfs
        .write("/pages/0002.pdf", &pages_showing(&["NEW"]))
        .expect("inserted");
    assert_eq!(committed.meaning, Write::InsertPages);
    assert_eq!(texts(&vfs), ["ONE", "NEW", "TWO"]);
}

#[test]
fn a_name_the_last_listing_bound_is_the_page_it_showed() {
    let (_backing, vfs) = mounted(&["ONE", "TWO", "THREE", "FOUR"]);
    assert_eq!(vfs.list("/pages").expect("listed").len(), 4);
    vfs.remove("/pages/0001.pdf").expect("deleted");
    // `0003.pdf` is still THREE, now at position 2, until the next listing.
    let committed = replace(&vfs, "/pages/0003.pdf", &pages_showing(&["NEWA", "NEWB"]));
    assert_eq!(committed.meaning, Write::ReplacePage);
    assert_eq!(texts(&vfs), ["TWO", "NEWA", "NEWB", "FOUR"]);
}

#[test]
fn the_names_after_a_replaced_page_follow_their_pages_until_the_next_listing() {
    let (_backing, vfs) = mounted(&["ONE", "TWO", "THREE", "FOUR"]);
    assert_eq!(vfs.list("/pages").expect("listed").len(), 4);
    replace(&vfs, "/pages/0002.pdf", &pages_showing(&["NEWA", "NEWB"]));
    let read = |path: &str| {
        vfs.open(path)
            .unwrap_or_else(|error| panic!("{path}: {error}"))
            .bytes()
            .to_vec()
    };
    // The listed `0003.pdf` is THREE, which two pages in place of one moved to position 4.
    let bound = read("/pages/0003.pdf");
    assert_eq!(vfs.list("/pages").expect("listed").len(), 5);
    assert_eq!(read("/pages/0004.pdf"), bound);
}

#[test]
fn a_staged_replacement_is_pending_as_one() {
    let (backing, vfs) = mounted(&["ONE", "TWO"]);
    let before = on_disk(&backing);
    let id = vfs
        .create_replacing("/pages/0001.pdf")
        .expect("staged as a replacement");
    vfs.write_at(id, 0, b"%PDF-").expect("written");
    let pending = vfs.pending();
    assert_eq!(pending.len(), 1);
    assert_eq!(pending[0].meaning, Write::ReplacePage);
    let abandoned = vfs.release(id).expect("never flushed");
    assert_eq!(abandoned.meaning, Write::ReplacePage);
    assert_eq!(on_disk(&backing), before, "nothing was committed");
}
