//! `Command::Save` into a file keyed on no `/ID` offers a whole copy, and `Command::SaveFreshCopy`
//! writes it under the document's own handler or at revision 6 (ADRs 4172, 4219 and 4331).
//!
//! The fixture is this file's own: a revision 2 standard security handler whose trailer states no
//! `/ID`, so §7.6.4.3.2 Algorithm 2 step (e) hashed an empty first identifier.

#![expect(
    clippy::expect_used,
    clippy::panic,
    reason = "the helpers every test here shares stop the test where the fixture is not what it states"
)]

use std::fmt::Write as _;

use md5::Digest as _;
use pdf_syntax::{Document, Limits, Object};
use viewer_core::{
    Command, CopyProtection, DocumentId, Edit, Event, HandlerCipher, Secret, Viewer,
};

const DOCUMENT: DocumentId = DocumentId(1);

/// §7.6.4.3.2 Algorithm 2 step (a)'s padding string, which is also the empty password padded.
const PAD: [u8; 32] = [
    0x28, 0xBF, 0x4E, 0x5E, 0x4E, 0x75, 0x8A, 0x41, 0x64, 0x00, 0x4E, 0x56, 0xFF, 0xFA, 0x01, 0x08,
    0x2E, 0x2E, 0x00, 0xB6, 0xD0, 0x68, 0x3E, 0x80, 0x2F, 0x0C, 0xA9, 0xFE, 0x64, 0x53, 0x69, 0x7A,
];

/// Table 22's flags: every permission, the reserved bits as the table fixes them.
const FLAGS: i32 = -4;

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
        "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] >>".to_owned(),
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

/// The fixture opened, a free-text annotation dragged onto it, and `Command::Save` refused with
/// the copy offered: the window's state at the moment the save-a-copy question is put up.
fn refused_with_an_edit() -> Viewer {
    let mut viewer = Viewer::new(800, 1000, 1.0);
    viewer
        .handle(Command::Open {
            id: DOCUMENT,
            bytes: unidentified().into(),
            password: None,
            fragment: None,
        })
        .for_each(drop);
    let edited: Vec<Event> = viewer
        .handle(Command::Edit(Edit::FreeText {
            from: (300.0, 300.0),
            to: (500.0, 400.0),
            colour: [0.0, 0.0, 0.0],
        }))
        .collect();
    assert!(
        edited
            .iter()
            .any(|event| matches!(event, Event::Dirty { dirty: true, .. })),
        "the drag added an annotation: {edited:?}"
    );

    let refused: Vec<Event> = viewer.handle(Command::Save).collect();
    // ADR 4331: the offer names the cipher the carried copy keeps, read from the document's own
    // handler — revision 2's Algorithm 1 with RC4 under Algorithm 2's 40-bit key.
    assert!(
        refused.iter().any(|event| matches!(
            event,
            Event::FreshCopyOffered { document, refusal, carried }
                if *document == DOCUMENT
                    && refusal.contains("Algorithm 2")
                    && *carried == Some(HandlerCipher::Rc4 { key_bits: 40 })
        )),
        "the refused update offers the copy: {refused:?}"
    );
    assert!(
        !refused
            .iter()
            .any(|event| matches!(event, Event::Saved { .. } | Event::Dirty { .. })),
        "nothing was written and the mark stands: {refused:?}"
    );
    viewer
}

/// The copy's bytes, from the `Event::FreshCopy` a `Command::SaveFreshCopy` answers with.
fn copied(viewer: &mut Viewer, protection: CopyProtection) -> Vec<u8> {
    let copied: Vec<Event> = viewer
        .handle(Command::SaveFreshCopy { protection })
        .collect();
    copied
        .iter()
        .find_map(|event| match event {
            Event::FreshCopy { document, bytes } if *document == DOCUMENT => Some(bytes.clone()),
            _ => None,
        })
        .unwrap_or_else(|| panic!("the copy is handed over: {copied:?}"))
}

/// The subtype of the first annotation on the copy's page: the edit, where the copy holds it.
fn first_annotation(copy: &Document) -> Vec<u8> {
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
    copy.get_key(annotation.as_dict().expect("an annotation"), "Subtype")
        .as_name()
        .map(|name| name.as_bytes().to_vec())
        .expect("a subtype")
}

#[test]
fn a_refused_save_offers_a_copy_and_the_copy_is_written_with_the_edit() {
    let mut viewer = refused_with_an_edit();
    let bytes = copied(&mut viewer, CopyProtection::Carried);
    let copy = Document::open_with_password(bytes, Limits::DEFAULT, "")
        .expect("the copy opens with the password the document opened with");
    assert_eq!(first_annotation(&copy), b"FreeText");
}

/// ADR 4331, the owner's `doc/questions/A1635`: the same question's other answer writes the copy
/// at §7.6.4's revision 6 under the two passwords typed for it. §7.6.4.3.3's Algorithm 2.A
/// retrieves the key from each, and the empty password the document opened with opens nothing.
#[test]
fn a_copy_asked_for_at_revision_6_opens_with_each_typed_password_and_no_other() {
    let mut viewer = refused_with_an_edit();
    let bytes = copied(
        &mut viewer,
        CopyProtection::Revision6 {
            user_password: Secret::from("reader".to_owned()),
            owner_password: Secret::from("keeper".to_owned()),
        },
    );
    for password in ["reader", "keeper"] {
        let copy = Document::open_with_password(bytes.clone(), Limits::DEFAULT, password)
            .unwrap_or_else(|error| panic!("the copy opens with {password}: {error}"));
        assert_eq!(first_annotation(&copy), b"FreeText");
        assert_eq!(copy.handler_cipher(), Some(HandlerCipher::Aes256));
        let handler = copy.get_key(copy.trailer(), "Encrypt");
        let handler = handler.as_dict().expect("the copy is encrypted");
        assert_eq!(copy.get_key(handler, "R").as_integer(), Some(6));
    }
    for wrong in ["", "reader!"] {
        assert!(
            Document::open_with_password(bytes.clone(), Limits::DEFAULT, wrong).is_err(),
            "{wrong:?} opens nothing"
        );
    }
}
