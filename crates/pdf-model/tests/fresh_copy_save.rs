//! `ViewState::save_with`: an edit into a file keyed on no `/ID` is written as a whole copy
//! encrypted afresh, where §7.5.6's update is refused (ADRs 4172 and 4219).
//!
//! The fixture is this file's own: a revision 2 standard security handler whose trailer states no
//! `/ID`, so §7.6.4.3.2 Algorithm 2 step (e) hashed an empty first identifier, and whose `/U` is
//! Algorithm 4's under that key. It holds no string and no stream, so nothing in it but `/U`
//! needs the cipher.

use std::fmt::Write as _;

use md5::Digest as _;
use pdf_model::view::{Markup, SaveError, Saving, ViewState};
use pdf_syntax::{Document, Limits, Object, ObjectId};

/// §7.6.4.3.2 Algorithm 2 step (a)'s padding string, which is also the empty password padded.
const PAD: [u8; 32] = [
    0x28, 0xBF, 0x4E, 0x5E, 0x4E, 0x75, 0x8A, 0x41, 0x64, 0x00, 0x4E, 0x56, 0xFF, 0xFA, 0x01, 0x08,
    0x2E, 0x2E, 0x00, 0xB6, 0xD0, 0x68, 0x3E, 0x80, 0x2F, 0x0C, 0xA9, 0xFE, 0x64, 0x53, 0x69, 0x7A,
];

/// Table 22's flags: every permission, the reserved bits as the table fixes them.
const FLAGS: i32 = -4;

/// The page the edit marks up.
const PAGE: ObjectId = ObjectId {
    number: 3,
    generation: 0,
};

/// RC4 over `data` under `key` — the cipher Algorithm 4 step (b) names.
fn rc4(key: &[u8], data: &mut [u8]) {
    let mut state: Vec<u8> = (0..=255).collect();
    let mut j: u8 = 0;
    for (i, byte) in (0..256).zip(key.iter().cycle()) {
        j = j.wrapping_add(state[i]).wrapping_add(*byte);
        state.swap(i, usize::from(j));
    }
    let (mut i, mut j) = (0u8, 0u8);
    for byte in data {
        i = i.wrapping_add(1);
        j = j.wrapping_add(state[usize::from(i)]);
        state.swap(usize::from(i), usize::from(j));
        let at = state[usize::from(i)].wrapping_add(state[usize::from(j)]);
        *byte ^= state[usize::from(at)];
    }
}

fn hex(bytes: &[u8]) -> String {
    let mut out = String::from("<");
    for byte in bytes {
        let _ = write!(out, "{byte:02X}");
    }
    out.push('>');
    out
}

/// One empty page, encrypted at revision 2 with the empty user password and no `/ID`.
fn unidentified() -> Vec<u8> {
    let owner_entry = [0x4F; 32];
    // Algorithm 2 steps (b) to (i), with step (e)'s identifier empty and n = 5.
    let mut hash = md5::Md5::new();
    hash.update(PAD);
    hash.update(owner_entry);
    hash.update(FLAGS.to_le_bytes());
    let key = hash.finalize()[..5].to_vec();
    // Algorithm 4 step (b).
    let mut user_entry = PAD;
    rc4(&key, &mut user_entry);
    let encrypt = format!(
        "<< /Filter /Standard /V 1 /R 2 /O {} /U {} /P {FLAGS} >>",
        hex(&owner_entry),
        hex(&user_entry)
    );
    let objects = [
        "<< /Type /Catalog /Pages 2 0 R >>".to_owned(),
        "<< /Type /Pages /Kids [3 0 R] /Count 1 >>".to_owned(),
        "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 200 200] >>".to_owned(),
        encrypt,
    ];
    let mut out = String::from("%PDF-1.4\n");
    let mut offsets = Vec::new();
    for (number, object) in (1..).zip(&objects) {
        offsets.push(out.len());
        let _ = write!(out, "{number} 0 obj\n{object}\nendobj\n");
    }
    let xref_at = out.len();
    out.push_str("xref\n0 5\n0000000000 65535 f \n");
    for offset in &offsets {
        let _ = writeln!(out, "{offset:010} 00000 n ");
    }
    let _ = write!(
        out,
        "trailer\n<< /Size 5 /Root 1 0 R /Encrypt 4 0 R >>\nstartxref\n{xref_at}\n%%EOF\n"
    );
    out.into_bytes()
}

/// A counter, so that the copy is a function of the test.
struct Counting(u8);

impl pdf_syntax::Entropy for Counting {
    fn fill(&mut self, out: &mut [u8]) -> bool {
        for byte in out {
            self.0 = self.0.wrapping_add(1);
            *byte = self.0;
        }
        true
    }
}

#[test]
fn a_refused_update_offers_a_copy_and_the_copy_holds_the_edit() {
    let source = unidentified();
    let document =
        Document::open_with_password(source.clone(), Limits::DEFAULT, "").expect("it opens");
    let mut view = ViewState::of(&document);
    let added = view
        .add_markup(
            &document,
            PAGE,
            Markup::Highlight,
            [1.0, 1.0, 0.0],
            &[[20.0, 120.0, 180.0, 120.0, 20.0, 100.0, 180.0, 100.0]],
        )
        .expect("one quadrilateral is something to mark up");

    let refused = view
        .save_with(&document, Saving::Incremental)
        .expect_err("ADR 4172: no update keys this file the same way");
    assert!(refused.offers_fresh_copy(), "{refused}");
    assert!(matches!(refused, SaveError::Update(_)));

    let written = view
        .save_with(
            &document,
            Saving::FreshCopy {
                encryption: pdf_syntax::write::CopyEncryption::Carried,
                entropy: &mut Counting(0),
            },
        )
        .expect("the copy is written");
    assert!(!written.unchanged, "a copy is a new file");
    assert_eq!(
        written.unsigned_copy,
        Some(pdf_syntax::serialize::Unsigning::default()),
        "the fixture is signed by nobody, so the copy removes nothing"
    );
    assert_eq!(document.bytes().whole().expect("held"), &source[..]);

    let copy = Document::open_with_password(written.bytes, Limits::DEFAULT, "")
        .expect("the copy opens with the reader's password");
    assert!(copy.is_encrypted(), "the copy is encrypted afresh");
    let catalog = copy.catalog().expect("a catalogue");
    let pages = copy.get_key(&catalog, "Pages");
    let kids = copy.get_key(pages.as_dict().expect("a page tree"), "Kids");
    let page = copy.resolve(kids.as_array().and_then(<[Object]>::first).expect("a page"));
    let annotations = copy.get_key(page.as_dict().expect("a page"), "Annots");
    let annotation = annotations
        .as_array()
        .and_then(<[Object]>::first)
        .map(|item| copy.resolve(item))
        .expect("the page carries the edit");
    assert_eq!(
        copy.get_key(annotation.as_dict().expect("an annotation"), "Subtype")
            .as_name()
            .map(pdf_syntax::Name::as_bytes),
        Some(&b"Highlight"[..]),
        "the edit {added:?} is in the copy"
    );
}
