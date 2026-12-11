//! What share of a corpus's decoded-image memory belongs to single-component images.
//!
//! `pdf_render::Image` holds every decoded image as straight RGBA8, four bytes a sample. Holding
//! a one-component image at one byte a sample would change every backend, so this counts what
//! that would reach: for each class of image colour, the number of image `XObject`s, their
//! samples (width times height) and the bytes they occupy as held today (samples times four).
//!
//! It reads image dictionaries only and decodes nothing. Every image `XObject` a page's resources
//! name is visited, through form `XObject`s' own `/Resources` (a visited set of object ids guards
//! against cycles), and each image stream counts once per document. ISO 32000-2 §8.9.5.1's
//! `/ColorSpace` and `/ImageMask`, §8.6.5.2's `CalGray`, §8.6.5.5's ICC `/N`, §8.6.6.3's `Indexed`
//! and §8.6.6.4's `Separation` and §8.6.6.5's `DeviceN` decide the class: `gray` (with
//! `DeviceGray`, `CalGray` and one-component `ICCBased` kept as sub-counts), `mask`,
//! `indexed-gray`, `rgb`, `cmyk`, `lab`, `separation-devicen` and `other`.
//!
//! ```sh
//! cargo run --release -p pdf-model --example image_component_census -- \
//!     [--every N] doc/pdf.js/test/pdfs [more directories]
//! ```
//!
//! `--every N` takes every N-th path of each directory's sorted list, a deterministic sample.
//! A document that does not open, or is encrypted past the empty password, is counted and left
//! out.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, missing_docs)]
#![allow(clippy::print_stdout, clippy::print_stderr)]
#![allow(
    clippy::arithmetic_side_effects,
    clippy::cast_precision_loss,
    clippy::too_many_lines,
    clippy::indexing_slicing,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "counters and byte totals over a corpus's image dictionaries, summarised in one \
              pass; a measurement rather than a shipped path"
)]

use std::collections::{BTreeMap, HashSet};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};

use pdf_syntax::{Dictionary, Document, Object, ObjectId, SyntaxError};

/// How far a colour space is followed into another one.
const MAX_DEPTH: usize = 8;

/// How far form `XObject`s are followed into each other.
const MAX_FORM_DEPTH: usize = 12;

/// The bytes an image holds per sample today.
const RGBA_BYTES: u128 = 4;

/// An image's colour space, as far as its component count and family go.
enum Space {
    /// `DeviceGray`, `G`, `CalGray` or a one-component ICC profile, with which of the three.
    Gray(&'static str),
    /// Three components: `DeviceRGB`, `RGB`, `CalRGB` or a three-component ICC profile.
    Rgb,
    /// Four components.
    Cmyk,
    /// `Lab`.
    Lab,
    /// `Separation` (one colourant) or `DeviceN` (the count it names).
    Separation(usize),
    /// `Indexed` over the base it names.
    Indexed(Box<Space>),
    /// Anything unresolved, with the name that says why.
    Other(String),
}

/// The census's class of one image.
fn class_of(space: &Space) -> String {
    match space {
        Space::Gray(_) => "gray".to_owned(),
        Space::Rgb => "rgb".to_owned(),
        Space::Cmyk => "cmyk".to_owned(),
        Space::Lab => "lab".to_owned(),
        Space::Separation(1) => "separation-devicen:1".to_owned(),
        Space::Separation(_) => "separation-devicen:many".to_owned(),
        Space::Indexed(base) => match base.as_ref() {
            Space::Gray(_) => "indexed-gray".to_owned(),
            Space::Indexed(_) => "other:Indexed-over-Indexed".to_owned(),
            other => class_of(other),
        },
        Space::Other(name) => format!("other:{name}"),
    }
}

/// Follows a colour space object to its family.
fn space_of(document: &Document, object: &Object, resources: &Dictionary, depth: usize) -> Space {
    if depth > MAX_DEPTH {
        return Space::Other("too-deep".to_owned());
    }
    let resolved = document.resolve(object);
    match &resolved {
        Object::Name(name) => match name.as_bytes() {
            b"DeviceGray" | b"G" => Space::Gray("DeviceGray"),
            b"DeviceRGB" | b"RGB" => Space::Rgb,
            b"DeviceCMYK" | b"CMYK" => Space::Cmyk,
            b"Pattern" => Space::Other("Pattern".to_owned()),
            bytes => {
                let shown = String::from_utf8_lossy(bytes).into_owned();
                let spaces = document.get_key(resources, "ColorSpace");
                let named = spaces
                    .as_dict()
                    .filter(|_| std::str::from_utf8(bytes).is_ok())
                    .map(|dict| document.get_key(dict, &shown));
                match named {
                    Some(found) if !matches!(found, Object::Null) => {
                        // A resource named after a family would loop through itself; the depth
                        // limit ends it.
                        space_of(document, &found, resources, depth + 1)
                    }
                    _ => Space::Other(format!("unresolved-name {shown}")),
                }
            }
        },
        Object::Array(items) => {
            let Some(head) = items.first().map(|head| document.resolve(head)) else {
                return Space::Other("empty-array".to_owned());
            };
            let Some(head) = head.as_name() else {
                return Space::Other("array-without-name".to_owned());
            };
            match head.as_bytes() {
                b"CalGray" => Space::Gray("CalGray"),
                b"CalRGB" => Space::Rgb,
                b"Lab" => Space::Lab,
                b"ICCBased" => {
                    let stream = items.get(1).map(|item| document.resolve(item));
                    let components = stream
                        .as_ref()
                        .and_then(Object::as_stream)
                        .and_then(|stream| document.get_key(&stream.dict, "N").as_integer());
                    match components {
                        Some(1) => Space::Gray("ICCBased-N1"),
                        Some(3) => Space::Rgb,
                        Some(4) => Space::Cmyk,
                        Some(n) => Space::Other(format!("ICCBased N={n}")),
                        None => Space::Other("ICCBased without N".to_owned()),
                    }
                }
                b"Indexed" | b"I" => items.get(1).map_or_else(
                    || Space::Other("Indexed without base".to_owned()),
                    |base| Space::Indexed(Box::new(space_of(document, base, resources, depth + 1))),
                ),
                b"Separation" => Space::Separation(1),
                b"DeviceN" => {
                    let names = items.get(1).map(|item| document.resolve(item));
                    let count = names
                        .as_ref()
                        .and_then(Object::as_array)
                        .map_or(0, <[_]>::len);
                    Space::Separation(count)
                }
                b"Pattern" => Space::Other("Pattern".to_owned()),
                // A one-element array naming a device family stands for the family.
                _ if items.len() == 1 => space_of(document, &items[0], resources, depth + 1),
                bytes => Space::Other(format!("array {}", String::from_utf8_lossy(bytes))),
            }
        }
        Object::Null => Space::Other("null".to_owned()),
        _ => Space::Other("not-a-colour-space".to_owned()),
    }
}

/// Whether `/Filter` names `JPXDecode` anywhere.
fn has_jpx(document: &Document, dict: &Dictionary) -> bool {
    let is_jpx = |object: &Object| {
        object
            .as_name()
            .is_some_and(|name| name.as_bytes() == b"JPXDecode")
    };
    match document.get_key(dict, "Filter") {
        Object::Array(items) => items.iter().any(|item| is_jpx(&document.resolve(item))),
        other => is_jpx(&other),
    }
}

/// Images, pixels and bytes, one row of the table.
#[derive(Default, Clone, Copy)]
struct Tally {
    images: u64,
    samples: u128,
}

impl Tally {
    fn add(&mut self, samples: u128) {
        self.images += 1;
        self.samples += samples;
    }

    fn merge(&mut self, other: Self) {
        self.images += other.images;
        self.samples += other.samples;
    }
}

/// One document's census, or a root's sum of them.
#[derive(Default)]
struct Census {
    classes: BTreeMap<String, Tally>,
    gray_sub: BTreeMap<&'static str, Tally>,
    /// `/BitsPerComponent` of the single-component images, by value (0 where unstated).
    single_bits: BTreeMap<i64, Tally>,
    unusable: u64,
}

impl Census {
    fn merge(&mut self, other: &Self) {
        for (class, tally) in &other.classes {
            self.classes.entry(class.clone()).or_default().merge(*tally);
        }
        for (sub, tally) in &other.gray_sub {
            self.gray_sub.entry(sub).or_default().merge(*tally);
        }
        for (bits, tally) in &other.single_bits {
            self.single_bits.entry(*bits).or_default().merge(*tally);
        }
        self.unusable += other.unusable;
    }

    fn total(&self) -> u128 {
        self.classes.values().map(|tally| tally.samples).sum()
    }

    fn single(&self) -> u128 {
        ["gray", "mask", "indexed-gray"]
            .iter()
            .filter_map(|class| self.classes.get(*class))
            .map(|tally| tally.samples)
            .sum()
    }
}

/// One image stream's dictionary, counted into `census`.
fn count_image(
    document: &Document,
    dict: &Dictionary,
    resources: &Dictionary,
    census: &mut Census,
) {
    let width = document.get_key(dict, "Width").as_number();
    let height = document.get_key(dict, "Height").as_number();
    let (Some(width), Some(height)) = (width, height) else {
        census.unusable += 1;
        return;
    };
    if width < 1.0 || height < 1.0 {
        census.unusable += 1;
        return;
    }
    let samples = (width as u128).saturating_mul(height as u128);
    let bits = document
        .get_key(dict, "BitsPerComponent")
        .as_integer()
        .unwrap_or(0);
    let mask = matches!(document.get_key(dict, "ImageMask"), Object::Boolean(true));
    let (class, sub) = if mask {
        ("mask".to_owned(), None)
    } else {
        let colour = dict.get("ColorSpace");
        match colour {
            None if has_jpx(document, dict) => ("jpx-unstated".to_owned(), None),
            None => ("other:no-ColorSpace".to_owned(), None),
            Some(colour) => {
                let space = space_of(document, colour, resources, 0);
                let sub = match &space {
                    Space::Gray(sub) => Some(*sub),
                    _ => None,
                };
                (class_of(&space), sub)
            }
        }
    };
    if matches!(class.as_str(), "gray" | "mask" | "indexed-gray") {
        census.single_bits.entry(bits).or_default().add(samples);
    }
    if let Some(sub) = sub {
        census.gray_sub.entry(sub).or_default().add(samples);
    }
    census.classes.entry(class).or_default().add(samples);
}

/// The key that names a stream once in a document.
fn identity(value: &Object, resolved: &Object) -> u64 {
    if let Some(ObjectId { number, generation }) = value.as_reference() {
        return (u64::from(number) << 16) | u64::from(generation);
    }
    let pointer = resolved
        .as_stream()
        .map_or(0, |stream| std::sync::Arc::as_ptr(stream) as usize as u64);
    pointer | (1 << 63)
}

/// Every image `XObject` a resource dictionary names, through form `XObject`s.
fn walk(
    document: &Document,
    resources: &Dictionary,
    depth: usize,
    seen: &mut HashSet<u64>,
    census: &mut Census,
) {
    if depth > MAX_FORM_DEPTH {
        return;
    }
    let xobjects = document.get_key(resources, "XObject");
    let Some(xobjects) = xobjects.as_dict() else {
        return;
    };
    for (_, value) in xobjects.iter() {
        let resolved = document.resolve(value);
        let Some(stream) = resolved.as_stream() else {
            continue;
        };
        if !seen.insert(identity(value, &resolved)) {
            continue;
        }
        match document.get_key(&stream.dict, "Subtype") {
            Object::Name(n) if n.as_bytes() == b"Image" => {
                count_image(document, &stream.dict, resources, census);
            }
            Object::Name(n) if n.as_bytes() == b"Form" => {
                let inner = document.get_key(&stream.dict, "Resources");
                // A form without its own resources draws under the page's (§8.10.2).
                let inner = inner.as_dict().unwrap_or(resources);
                walk(document, inner, depth + 1, seen, census);
            }
            _ => {}
        }
    }
}

/// What opening and walking one file came to.
enum Outcome {
    Read(Census),
    Skipped,
    Failed,
}

/// One document's census.
fn read_file(path: &Path) -> Outcome {
    let Ok(bytes) = std::fs::read(path) else {
        return Outcome::Failed;
    };
    let document = match Document::open(bytes) {
        Ok(document) => document,
        Err(SyntaxError::PasswordRequired | SyntaxError::UnsupportedEncryption { .. }) => {
            return Outcome::Skipped;
        }
        Err(_) => return Outcome::Failed,
    };
    let walked = catch_unwind(AssertUnwindSafe(|| {
        let mut census = Census::default();
        let mut seen = HashSet::new();
        let pages = pdf_model::Pages::new(&document);
        for index in 0..pages.len() {
            if let Some(page) = pages.get(index) {
                walk(&document, &page.resources, 0, &mut seen, &mut census);
            }
        }
        census
    }));
    walked.map_or(Outcome::Failed, Outcome::Read)
}

/// Every `.pdf` under `root`, recursively, sorted.
fn collect(root: &Path, out: &mut Vec<PathBuf>) {
    if root.is_file() {
        out.push(root.to_path_buf());
        return;
    }
    let Ok(entries) = std::fs::read_dir(root) else {
        eprintln!("cannot read {}", root.display());
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect(&path, out);
        } else if path
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("pdf"))
        {
            out.push(path);
        }
    }
}

const GIB: f64 = 1_073_741_824.0;

fn gib(samples: u128) -> f64 {
    (samples * RGBA_BYTES) as f64 / GIB
}

fn share(part: u128, whole: u128) -> f64 {
    if whole == 0 {
        0.0
    } else {
        part as f64 * 100.0 / whole as f64
    }
}

fn main() {
    let mut every = 1_usize;
    let mut roots: Vec<String> = Vec::new();
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        if arg == "--every" {
            every = args
                .next()
                .and_then(|n| n.parse().ok())
                .filter(|n| *n > 0)
                .expect("--every takes a positive number");
        } else {
            roots.push(arg);
        }
    }
    for root in &roots {
        let mut files = Vec::new();
        collect(Path::new(root), &mut files);
        files.sort();
        let files: Vec<PathBuf> = files.into_iter().step_by(every).collect();
        let outcomes: Vec<(PathBuf, Outcome)> = files
            .into_iter()
            .map(|path| {
                let outcome = read_file(&path);
                (path, outcome)
            })
            .collect();

        let mut sum = Census::default();
        let (mut read, mut skipped, mut failed) = (0_u64, 0_u64, 0_u64);
        let mut documents: Vec<(&Path, u128, u128)> = Vec::new();
        for (path, outcome) in &outcomes {
            match outcome {
                Outcome::Read(census) => {
                    read += 1;
                    sum.merge(census);
                    documents.push((path, census.single(), census.total()));
                }
                Outcome::Skipped => skipped += 1,
                Outcome::Failed => failed += 1,
            }
        }
        let total = sum.total();
        println!("== {root} (every {every})");
        println!(
            "files read {read}, skipped (encrypted) {skipped}, failed {failed}; images with no \
             usable size {}",
            sum.unusable
        );
        println!("total RGBA {:.3} GiB", gib(total));
        println!(
            "{:<44} {:>9} {:>16} {:>10} {:>7}",
            "class", "images", "samples", "RGBA GiB", "share"
        );
        for (class, tally) in &sum.classes {
            println!(
                "{class:<44} {:>9} {:>16} {:>10.3} {:>6.2}%",
                tally.images,
                tally.samples,
                gib(tally.samples),
                share(tally.samples, total)
            );
        }
        for (sub, tally) in &sum.gray_sub {
            println!(
                "  gray sub-count {sub:<22} {:>9} {:>16} {:>10.3} {:>6.2}%",
                tally.images,
                tally.samples,
                gib(tally.samples),
                share(tally.samples, total)
            );
        }
        for (bits, tally) in &sum.single_bits {
            println!(
                "  single-component /BitsPerComponent {bits:<3} {:>9} {:>16} {:>10.3}",
                tally.images,
                tally.samples,
                gib(tally.samples)
            );
        }
        println!(
            "single-component (gray+mask+indexed-gray): {:.3} GiB, {:.2}% of the root",
            gib(sum.single()),
            share(sum.single(), total)
        );
        documents.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(b.0)));
        println!(
            "top 15 documents by single-component RGBA bytes (single GiB / total GiB / samples):"
        );
        for (path, single, whole) in documents.iter().take(15) {
            println!(
                "  {:>9.3} {:>9.3} {:>14}  {}",
                gib(*single),
                gib(*whole),
                single,
                path.display()
            );
        }
        println!();
    }
}
