//! A document whose pages share what the pages of one document share, written when a gate asks
//! for it.
//!
//! **What it is for.** Review 2327's G1 (H01, H02, H03) found that nothing an interpretation
//! decodes or parses outlives its page but fonts, and that no gate could see it: every
//! `turn_path` row turns onto a page of a document the device has not drawn. This document is the
//! row that can: three pages drawing one resource dictionary — a `DCTDecode` photograph in an
//! `ICCBased` space under a `/SMask` (§8.9.5, §11.6.5.2), a `FlateDecode` picture in the same
//! space, a fill in that space by `cs`, and a `DeviceCMYK` fill — in a file whose catalogue names
//! a §14.11.5 output intent with a full-size press profile. A page turn inside it repeats every
//! piece of that work unless something keeps it across pages (ADR 3999).
//!
//! **Why it is written here rather than committed.** Its output intent's profile is the
//! committed `data/icc/GRACoL2006_Coated1v2.icc`, 2.7 MB, and a second copy of it inside a
//! committed PDF would be the largest PDF in the tree for one byte of information. The photograph
//! is the one ingredient no code here can make, and it is committed beside this file:
//! `tests/fixtures/shared-photograph.jpg`, written by `ImageMagick` 7.1.1-43 as
//! `convert -size 2000x2000 -seed 2358 plasma:fractal -blur 0x6 -quality 80 -sampling-factor 2x2
//! -strip`, a 2 000 × 2 000 baseline JPEG with 4:2:0 chroma — the size review 2327's first
//! measurement names. Every other sample is computed below, so the bytes are a function of the
//! two committed files and this code.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

/// The name a check file's row gives this document: a path under `generated/` is resolved by
/// [`resolve`] rather than read from the tree.
pub(crate) const ROW_PATH: &str = "generated/shared-resources.pdf";

/// Where the row's `path` is read from: the tree for a committed document, and for
/// [`ROW_PATH`] the file [`write`] leaves in Cargo's directory for integration tests' files.
pub(crate) fn resolve(root: &Path, path: &str) -> PathBuf {
    if path == ROW_PATH {
        PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("shared-resources.pdf")
    } else {
        root.join(path)
    }
}

/// Writes the document where [`resolve`] finds it, and returns that path.
///
/// # Panics
///
/// Where an ingredient is unreadable or the file cannot be written: a gate that cannot build its
/// input stops rather than measuring something else.
pub(crate) fn write(root: &Path) -> PathBuf {
    let path = resolve(root, ROW_PATH);
    let bytes = document(root);
    std::fs::write(&path, bytes)
        .unwrap_or_else(|error| panic!("{} is writable: {error}", path.display()));
    path
}

/// The photograph's side, in samples.
const PHOTOGRAPH: usize = 2000;

/// The `FlateDecode` picture's side, in samples.
const PICTURE: usize = 1000;

/// The document's bytes.
fn document(root: &Path) -> Vec<u8> {
    let read = |relative: &str| {
        std::fs::read(root.join(relative))
            .unwrap_or_else(|error| panic!("{relative} is readable: {error}"))
    };
    let photograph = read("crates/render-raster/tests/fixtures/shared-photograph.jpg");
    let press = read("data/icc/GRACoL2006_Coated1v2.icc");
    let screen = read("data/icc/sRGB2014.icc");
    let (mask, picture) = samples();
    let flate =
        |data: &[u8]| pdf_syntax::serialize::flate_encode(data, 6).expect("zlib encodes a Vec");

    let mut objects: Vec<Vec<u8>> = Vec::new();
    // 1 catalogue, 2 page tree, 3 shared resources, 4 photograph, 5 picture, 6 screen profile,
    // 7 the ICCBased space, 8 output intent, 9 mask, 10 press profile, 11.. pages and contents.
    objects.push(b"<< /Type /Catalog /Pages 2 0 R /OutputIntents [8 0 R] >>".to_vec());
    objects.push(b"<< /Type /Pages /Kids [11 0 R 13 0 R 15 0 R] /Count 3 >>".to_vec());
    objects.push(
        b"<< /XObject << /Photograph 4 0 R /Picture 5 0 R >> /ColorSpace << /Screen 7 0 R >> >>"
            .to_vec(),
    );
    objects.push(stream(
        &format!(
            "/Type /XObject /Subtype /Image /Width {PHOTOGRAPH} /Height {PHOTOGRAPH} \
             /BitsPerComponent 8 /ColorSpace 7 0 R /SMask 9 0 R /Filter /DCTDecode"
        ),
        &photograph,
    ));
    objects.push(stream(
        &format!(
            "/Type /XObject /Subtype /Image /Width {PICTURE} /Height {PICTURE} \
             /BitsPerComponent 8 /ColorSpace 7 0 R /Filter /FlateDecode"
        ),
        &flate(&picture),
    ));
    objects.push(stream("/N 3 /Filter /FlateDecode", &flate(&screen)));
    objects.push(b"[/ICCBased 6 0 R]".to_vec());
    objects.push(
        b"<< /Type /OutputIntent /S /GTS_PDFX /OutputConditionIdentifier (CGATS TR 006) \
          /Info (GRACoL2006_Coated1v2) /DestOutputProfile 10 0 R >>"
            .to_vec(),
    );
    objects.push(stream(
        &format!(
            "/Type /XObject /Subtype /Image /Width {PHOTOGRAPH} /Height {PHOTOGRAPH} \
             /BitsPerComponent 8 /ColorSpace /DeviceGray /Filter /FlateDecode"
        ),
        &flate(&mask),
    ));
    objects.push(stream("/N 4 /Filter /FlateDecode", &flate(&press)));
    for page in 0..3_u32 {
        let contents = page.saturating_mul(2).saturating_add(12);
        objects.push(
            format!(
                "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Resources 3 0 R \
                 /Contents {contents} 0 R >>"
            )
            .into_bytes(),
        );
        // Each page places the shared resources at its own offsets, so no two pages draw the
        // same list.
        let shift = page.saturating_mul(30);
        let content = format!(
            "0.1 0.05 0 0.02 k 0 0 612 792 re f\n\
             q 400 0 0 400 {} 330 cm /Photograph Do Q\n\
             q 200 0 0 200 {} 80 cm /Picture Do Q\n\
             /Screen cs 0.8 0.3 0.1 sc 60 {} 140 40 re f\n",
            shift.saturating_add(106),
            shift.saturating_add(40),
            shift.saturating_add(40),
        );
        objects.push(stream("/Filter /FlateDecode", &flate(content.as_bytes())));
    }

    let mut file = b"%PDF-1.7\n%\xe2\xe3\xcf\xd3\n".to_vec();
    let mut offsets = Vec::with_capacity(objects.len());
    for (index, body) in objects.iter().enumerate() {
        offsets.push(file.len());
        file.extend_from_slice(format!("{} 0 obj\n", index.saturating_add(1)).as_bytes());
        file.extend_from_slice(body);
        file.extend_from_slice(b"\nendobj\n");
    }
    let xref = file.len();
    let size = objects.len().saturating_add(1);
    let mut table = format!("xref\n0 {size}\n0000000000 65535 f \n");
    for offset in offsets {
        let _ = writeln!(table, "{offset:010} 00000 n ");
    }
    let _ = write!(
        table,
        "trailer\n<< /Size {size} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n"
    );
    file.extend_from_slice(table.as_bytes());
    file
}

/// The photograph's mask and the picture, computed.
fn samples() -> (Vec<u8>, Vec<u8>) {
    // The mask is a disc fading to nothing at the photograph's edge, so §11.6.5.2's mask leaves
    // samples of every opacity; the picture is two ramps and a pattern, so it is not a flat fill
    // Flate would reduce to nothing.
    let mask: Vec<u8> = (0..PHOTOGRAPH * PHOTOGRAPH)
        .map(|at| {
            let (x, y) = ((at % PHOTOGRAPH) as f64, (at / PHOTOGRAPH) as f64);
            let centre = PHOTOGRAPH as f64 / 2.0;
            let distance = (x - centre).hypot(y - centre) / centre;
            level(1.0 - distance)
        })
        .collect();
    let picture: Vec<u8> = (0..PICTURE * PICTURE)
        .flat_map(|at| {
            let (x, y) = (at % PICTURE, at / PICTURE);
            let byte = |value: usize| u8::try_from(value & 0xff).expect("masked to a byte");
            [byte(x / 4), byte(y / 4), byte(x ^ y)]
        })
        .collect();
    (mask, picture)
}

/// `fraction` of full scale as an 8-bit sample.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "clamped to 0..=1 and scaled to 0..=255 before the cast, so it is a byte"
)]
fn level(fraction: f64) -> u8 {
    (255.0 * fraction.clamp(0.0, 1.0)).round() as u8
}

/// A stream object's body: the dictionary's own entries, its `/Length`, and the data.
fn stream(entries: &str, data: &[u8]) -> Vec<u8> {
    let mut body = format!("<< {entries} /Length {} >>\nstream\n", data.len()).into_bytes();
    body.extend_from_slice(data);
    body.extend_from_slice(b"\nendstream");
    body
}
