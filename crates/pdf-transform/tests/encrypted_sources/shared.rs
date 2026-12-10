//! The encrypted sources `tests/encrypted_sources.rs` carries through every seam verb and
//! `pdf-archive-convert`'s `tests/encrypted_sources.rs` carries through the conversion, built once
//! from §7.6's algorithms, with the check both make of a clear output's streams (ADR 5725).

#![expect(
    clippy::expect_used,
    clippy::arithmetic_side_effects,
    reason = "test fixtures: a fixture that cannot exercise the rule must fail loudly, and the \
              arithmetic is §7.6.3's own — byte counters XORed into a key, a sum of lengths"
)]

use std::fmt::Write as _;

use md5::{Digest, Md5};
use pdf_model::Pages;
use pdf_syntax::{Dictionary, Document, Name, Object, ObjectId, Stream};
use rc4::{KeyInit, StreamCipher};

/// What page one of every fixture shows.
pub(crate) const FIRST: &str = "CARRIED";

/// What page two shows.
pub(crate) const SECOND: &str = "SECOND";

/// §7.6.4.3.2 step (a)'s padding string, verbatim from the clause.
const PADDING: [u8; 32] = [
    0x28, 0xBF, 0x4E, 0x5E, 0x4E, 0x75, 0x8A, 0x41, 0x64, 0x00, 0x4E, 0x56, 0xFF, 0xFA, 0x01, 0x08,
    0x2E, 0x2E, 0x00, 0xB6, 0xD0, 0x68, 0x3E, 0x80, 0x2F, 0x0C, 0xA9, 0xFE, 0x64, 0x53, 0x69, 0x7A,
];

/// The first element of the RC4 fixture's file identifier, which Algorithms 2 and 5 hash.
const ID0: [u8; 16] = *b"rc4-fixture-id-0";

/// Table 22's `/P` with every permission granted.
const EVERYTHING: i32 = -4;

/// The operators of a page showing `word` in Helvetica.
fn showing(word: &str) -> Vec<u8> {
    format!("BT /F1 12 Tf 20 100 Td ({word}) Tj ET").into_bytes()
}

/// A classic-table file of these numbered object bodies, `trailer` added to its trailer.
fn assemble(objects: &[Vec<u8>], trailer: &str) -> Vec<u8> {
    let mut bytes = b"%PDF-1.7\n".to_vec();
    let mut offsets = Vec::new();
    for (index, object) in objects.iter().enumerate() {
        offsets.push(bytes.len());
        bytes.extend_from_slice(format!("{} 0 obj\n", index + 1).as_bytes());
        bytes.extend_from_slice(object);
        bytes.extend_from_slice(b"\nendobj\n");
    }
    let xref = bytes.len();
    bytes.extend_from_slice(
        format!("xref\n0 {}\n0000000000 65535 f \n", objects.len() + 1).as_bytes(),
    );
    for offset in offsets {
        bytes.extend_from_slice(format!("{offset:010} 00000 n \n").as_bytes());
    }
    bytes.extend_from_slice(
        format!(
            "trailer\n<< /Size {} /Root 1 0 R {trailer}>>\nstartxref\n{xref}\n%%EOF\n",
            objects.len() + 1
        )
        .as_bytes(),
    );
    bytes
}

/// A stream object of `data`, `entries` stated before its `/Length`.
fn stream(entries: &str, data: &[u8]) -> Vec<u8> {
    let mut out = format!("<< {entries}/Length {} >>\nstream\n", data.len()).into_bytes();
    out.extend_from_slice(data);
    out.extend_from_slice(b"\nendstream");
    out
}

/// Two pages showing [`FIRST`] and [`SECOND`]; `encode` turns each content stream's object number
/// and plaintext into the bytes the file holds, and `first_entries` is stated in page one's
/// content stream's dictionary.
pub(crate) fn two_pages(
    first_entries: &str,
    encode: &dyn Fn(u32, &[u8]) -> Vec<u8>,
    trailer: &str,
    more: Vec<Vec<u8>>,
) -> Vec<u8> {
    let page = |contents: u32| {
        format!(
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 200 200] /Resources << /Font << /F1 5 0 \
             R >> >> /Contents {contents} 0 R >>"
        )
        .into_bytes()
    };
    let mut objects = vec![
        b"<< /Type /Catalog /Pages 2 0 R >>".to_vec(),
        b"<< /Type /Pages /Kids [3 0 R 6 0 R] /Count 2 >>".to_vec(),
        page(4),
        stream(first_entries, &encode(4, &showing(FIRST))),
        b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>".to_vec(),
        page(7),
        stream("", &encode(7, &showing(SECOND))),
    ];
    objects.extend(more);
    assemble(&objects, trailer)
}

/// The fixture in the clear.
fn clear() -> Vec<u8> {
    two_pages("", &|_, data| data.to_vec(), "", Vec::new())
}

/// Opens `bytes` with the empty user password.
pub(crate) fn read(bytes: &[u8]) -> Document {
    Document::open(bytes.to_vec()).expect("the file opens")
}

/// [`clear`] written again under §7.6.4's standard security handler at `/V` 5 (AES-256), with the
/// empty user password, so that it opens without one.
pub(crate) fn under_aes() -> Vec<u8> {
    use pdf_syntax::serialize::{Assembly, Form, Options};
    let source = clear();
    let document = read(&source);
    let mut assembly = Assembly::new(vec![&document]);
    for number in 1..=7 {
        assembly
            .copy(0, ObjectId::new(number, 0))
            .expect("the fixture's object copies");
    }
    assembly.set_root(ObjectId::new(1, 0));
    let mut out = Vec::new();
    pdf_syntax::serialize_encrypted(
        &assembly,
        pdf_syntax::Version { major: 1, minor: 7 },
        Options::new(Form::Table),
        &pdf_syntax::Protection::owner_only("source-owner"),
        &mut pdf_syntax::SystemEntropy,
        &mut out,
    )
    .expect("the fixture is encrypted");
    out
}

/// RC4 under `key`.
fn rc4(key: &[u8], data: &[u8]) -> Vec<u8> {
    let mut out = data.to_vec();
    let mut cipher = rc4::Rc4::new_from_slice(key).expect("RC4 takes 1 to 256 key bytes");
    cipher.apply_keystream(&mut out);
    out
}

/// MD5 over several pieces in order.
fn md5(pieces: &[&[u8]]) -> [u8; 16] {
    let mut hash = Md5::new();
    for piece in pieces {
        hash.update(piece);
    }
    hash.finalize().into()
}

/// §7.6.4.3.2 step (a): a password padded or truncated to 32 bytes.
fn padded(password: &[u8]) -> [u8; 32] {
    let mut out = PADDING;
    let used = password.len().min(32);
    out[..used].copy_from_slice(&password[..used]);
    out[used..].copy_from_slice(&PADDING[..32 - used]);
    out
}

/// The RC4 fixture's file encryption key, `/O` and `/U`: §7.6.4.4.2 Algorithm 3,
/// §7.6.4.3.2 Algorithm 2 and §7.6.4.4.4 Algorithm 5 at revision 4, a sixteen-byte key, the empty
/// user password.
fn rc4_keys() -> ([u8; 16], Vec<u8>, Vec<u8>) {
    let user = padded(b"");
    // Algorithm 3: the owner password's key, MD5 fifty more times (step (c)).
    let mut owner_key = md5(&[&padded(b"source-owner")]);
    for _ in 0..50 {
        owner_key = md5(&[&owner_key]);
    }
    // Steps (e) to (g): the padded user password under that key, nineteen more rounds.
    let mut owner_entry = rc4(&owner_key, &user);
    for counter in 1..=19_u8 {
        let round: Vec<u8> = owner_key.iter().map(|byte| byte ^ counter).collect();
        owner_entry = rc4(&round, &owner_entry);
    }
    // Algorithm 2 steps (a) to (e) and (h).
    let mut key = md5(&[&user, &owner_entry, &EVERYTHING.to_le_bytes(), &ID0]);
    for _ in 0..50 {
        key = md5(&[&key]);
    }
    // Algorithm 5: MD5 of the padding and the identifier, under the key, nineteen more rounds,
    // and sixteen bytes of arbitrary padding (step (f)).
    let mut user_entry = rc4(&key, &md5(&[&PADDING, &ID0]));
    for counter in 1..=19_u8 {
        let round: Vec<u8> = key.iter().map(|byte| byte ^ counter).collect();
        user_entry = rc4(&round, &user_entry);
    }
    user_entry.extend_from_slice(&[0xA5; 16]);
    (key, owner_entry, user_entry)
}

/// Uppercase hexadecimal.
fn hex(bytes: &[u8]) -> String {
    bytes.iter().fold(String::new(), |mut out, byte| {
        let _ = write!(out, "{byte:02X}");
        out
    })
}

/// [`clear`] under §7.6.4's standard security handler at `/V` 4 `/R` 4 with an RC4 crypt filter
/// (Table 25's `/CFM /V2`), `first_entries` stated in page one's content stream's dictionary.
pub(crate) fn under_rc4_stating(first_entries: &str) -> Vec<u8> {
    let (key, owner_entry, user_entry) = rc4_keys();
    // §7.6.3.2 Algorithm 1 steps (a) to (d): the object's key, "up to a maximum of 16" bytes.
    let encode = move |number: u32, data: &[u8]| {
        let number = number.to_le_bytes();
        let object_key = md5(&[&key, &number[..3], &[0, 0]]);
        rc4(&object_key, data)
    };
    let encrypt = format!(
        "<< /Filter /Standard /V 4 /R 4 /Length 128 /CF << /StdCF << /CFM /V2 /AuthEvent \
         /DocOpen /Length 16 >> >> /StmF /StdCF /StrF /StdCF /O <{}> /U <{}> /P {EVERYTHING} >>",
        hex(&owner_entry),
        hex(&user_entry)
    );
    let id = hex(&ID0);
    two_pages(
        first_entries,
        &encode,
        &format!("/Encrypt 8 0 R /ID [<{id}> <{id}>] "),
        vec![encrypt.into_bytes()],
    )
}

/// [`clear`] under RC4.
pub(crate) fn under_rc4() -> Vec<u8> {
    under_rc4_stating("")
}

/// `encrypted` with page one's content stream naming its crypt filter itself: §7.4.10's `/Crypt`
/// first in `/Filter`, Table 14's `/Name` the document's own `/StdCF`, written back by an update
/// that encrypts it under that filter (§7.6.6).
pub(crate) fn with_own_crypt_filter(encrypted: &[u8]) -> Vec<u8> {
    let document = read(encrypted);
    let id = ObjectId::new(4, 0);
    let held = document.get(id);
    let held = held.as_stream().expect("page one's content stream");
    let mut dict = held.dict.clone();
    dict.insert(
        Name::new(&b"Filter"[..]),
        Object::Array(vec![Object::Name(Name::new(&b"Crypt"[..]))].into()),
    );
    let mut parms = Dictionary::new();
    parms.insert(
        Name::new(&b"Name"[..]),
        Object::Name(Name::new(&b"StdCF"[..])),
    );
    dict.insert(
        Name::new(&b"DecodeParms"[..]),
        Object::Array(vec![Object::Dictionary(parms)].into()),
    );
    let replacement = Object::Stream(std::sync::Arc::new(Stream {
        dict,
        data: held.data.clone(),
        decryption_failed: false,
    }));
    let updated = pdf_syntax::write::incremental_update(
        &document,
        &std::collections::BTreeMap::from([(id, replacement)]),
    )
    .expect("the fixture's update is written");
    assert_eq!(
        texts(&updated),
        [FIRST, SECOND],
        "the plant: the stream decrypts through its own /Crypt filter"
    );
    updated
}

/// Each page's text, trimmed.
pub(crate) fn texts(bytes: &[u8]) -> Vec<String> {
    let document = read(bytes);
    let pages = Pages::new(&document);
    (0..pages.len())
        .map(|index| {
            let page = pages.get(index).expect("a page");
            pdf_model::interpret(&document, &page)
                .text
                .trim()
                .to_owned()
        })
        .collect()
}

/// In a clear output, the reader holds each stream's bytes as the file holds them: so §7.3.8.2's
/// `/Length` equals them, and no `/Filter` names `/Crypt`, which Table 14's `/Name` would make
/// name an entry of a `/CF` this file does not have.
pub(crate) fn every_stream_is_written_as_stated(
    verb: &dyn std::fmt::Debug,
    name: &str,
    document: &Document,
) {
    let size = document
        .trailer()
        .get("Size")
        .and_then(Object::as_integer)
        .and_then(|size| u32::try_from(size).ok())
        .expect("the trailer states /Size");
    for number in 1..size {
        let id = document.defined_id(number);
        let Object::Stream(stream) = document.get(id) else {
            continue;
        };
        if stream
            .dict
            .get("Type")
            .and_then(Object::as_name)
            .map(Name::as_bytes)
            == Some(b"XRef")
        {
            continue;
        }
        let stated = document.resolve(stream.dict.get("Length").unwrap_or(&Object::Null));
        assert_eq!(
            stated.as_integer(),
            i64::try_from(stream.data.len()).ok(),
            "{verb:?} {name}: object {id:?}'s /Length states the bytes written"
        );
        let filter = document.resolve(stream.dict.get("Filter").unwrap_or(&Object::Null));
        let names_crypt = match &filter {
            Object::Name(name) => name.as_bytes() == b"Crypt",
            Object::Array(stages) => stages.iter().any(|stage| {
                stage
                    .as_name()
                    .is_some_and(|name| name.as_bytes() == b"Crypt")
            }),
            _ => false,
        };
        assert!(!names_crypt, "{verb:?} {name}: object {id:?} names /Crypt");
    }
}
