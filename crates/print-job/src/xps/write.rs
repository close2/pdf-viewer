//! The print display list written as an XPS package (ECMA-388, first edition), by RFC 0017 §3.5's
//! table.
//!
//! # The shape of a page
//!
//! A `FixedPage` holds one root `<Canvas>` whose `RenderTransform` takes the list's space — ISO
//! 32000-2's default user space, points with y up — to section 10.3's page units, 1/96 inch with y
//! down, and whose `Clip` is the list's content clip (§14.11.2.1). Every command is then written
//! in the list's own coordinates under that one transform, so a number in the markup is the list's
//! number, unconverted. Inside it:
//!
//! - a **clip** is a `<Canvas>` whose `Clip` is a `PathGeometry` carrying the clip's own transform
//!   and fill rule (sections 11.2.1, 14.3), one canvas per link of the list's clip chain — a run of
//!   rectangles each inside the last being one canvas, its innermost (ADR 4472) — held open across
//!   consecutive commands that share the chain (ADR 4423 point 4);
//! - a **group** — isolated, non-knockout, `Normal` — is a `<Canvas>` with an `Opacity`, written
//!   even where it is 1 so that the reader knows the canvas for a group (ADR 4425 point 1): section
//!   18.5 composes such a canvas on a transparent temporary surface, which is §11.4's isolated group.
//!   A group whose alpha is shape is written without its own clip where its elements are all
//!   painted inside it (`classify::blit_clip`, ADR 4469);
//! - an **alpha soft mask** is the `OpacityMask` of a canvas around the masked command, a
//!   `VisualBrush` whose visual is the mask's commands at the page's own scale (sections 13.4, 13.8);
//! - a **fill** or **stroke** is a `<Path>` whose `RenderTransform` is the command's transform, its
//!   colour an opaque `#FFRRGGBB` and its alpha the path's `Opacity` (sections 11.1, 14.1, 15.2);
//! - an **image** is a `<Path>` over the unit square with an `ImageBrush` of a PNG part — or, in a
//!   job whose [`Options::jpeg_passthrough`] asks for it, of the document's own JPEG where
//!   [`super::passthrough`] finds it qualifies (section 9.1.5.1, ADR 4493) — (sections
//!   9.1.5.2, 13.3), flipped so that the first row of samples is at the top, as §8.9.4 places it:
//!   the oracle's reduction of its samples where they are finer than the job (ADR 4471), and, where
//!   the oracle draws it by §10.7.4's pixel centres, the pixels it draws at whole job pixels under
//!   the image's square as a clip (ADR 4470).
//!
//! A glyph the interpretation's side table names ([`PageToWrite::glyphs`]) is a glyph of a
//! `<Glyphs>` run over a font rebuilt from the list's outlines, so that the page keeps its text
//! ([`super::runs`], ADRs 4422 and 4477 to 4480). Any other path drawn more than once — a glyph the
//! table does not name, a repeated mark — is one `PathGeometry` in the page's resource dictionary,
//! referenced per use (section 14.2), within section 18.2's 10 000 resources.
//!
//! # Fallbacks
//!
//! A top-level command any part of which [`Construct`] names is the oracle's raster of every command
//! up to and including it, over its bounding box at the job's resolution, placed opaque where it
//! stood, with the commands after it written over it (ADR 4427 point 1's *region*). Consecutive such
//! commands share one region. A page whose regions cover more than half of it, or whose list carries
//! a state the oracle applies to everything (`classify::page_state`), is one raster of the page.
//! Each is a [`Fallback`] in the answer, so the job's report names it (ADR 4427 point 2).

use std::collections::{BTreeSet, HashMap};
use std::fmt::Write as _;
use std::hash::{Hash as _, Hasher as _};
use std::sync::Arc;

use pdf_render::{
    ClipId, Command, DisplayList, FillRule, Image, ImageSource, LineCap, LineJoin, Paint, Path,
    PathCommand, Point, Raster, Rasterizer as _, Rect, SoftMaskId, Stroke, TargetSpec, Transform,
};

use super::classify::{self, Construct, Link, Mitre};
use super::figures;
use super::markup::{MOST_ELEMENTS, colour, fill_rule_name, matrix, path_data};
use super::names;
use super::native::{self, ColourAsSrgb, ColoursSent, PageColours, ProfileParts};
use super::passthrough::{ImageAsPng, ImagesPassed, Passed, Verdicts};
use super::runs::{self, GlyphAsPath, GlyphsAsPaths, PageGlyphs, Run, RunFill};
use super::zip::{self, Entry, ZipError};
use crate::ticket::Ticket;

/// One page of a job: its print display list and the raster the job would draw it onto.
#[derive(Debug, Clone, Copy)]
pub struct PageToWrite<'a> {
    /// The page's marks under the print intent (ADR 4339 point 1).
    pub list: &'a DisplayList,
    /// The job's resolution, at which fallbacks are drawn and against which a stroke's thinness
    /// and an image's magnification are judged.
    pub target: TargetSpec,
    /// Which of the list's fills are glyphs, of which font and character (ADR 4422 point 2): the
    /// fills it names are written as glyph runs over fonts rebuilt from their outlines, so that
    /// the page keeps its text. Empty for a list whose glyphs are to stay paths.
    pub glyphs: &'a [pdf_render::GlyphMark],
    /// Which of the list's images were decoded from a `DCTDecode` codestream, and that codestream
    /// (ADR 4493): read only where [`Options::jpeg_passthrough`] asks. Empty for a list whose
    /// images are all to be PNG.
    pub images: &'a [pdf_render::ImageMark],
    /// Which of the list's solid fills and strokes are an `ICCBased` colour, with its components
    /// and profile (ADRs 4618 and 4619): read only where [`Options::native_colour`] asks. Empty for
    /// a list whose colours are all to be sRGB.
    pub colours: &'a [pdf_render::ColourMark],
}

/// What a job asks of the writer beyond its pages and its ticket.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Options {
    /// Write an image decoded from a `DCTDecode` codestream as that codestream, where it qualifies
    /// and `pdf-sandbox` has decoded it once to exactly the oracle's samples
    /// ([`super::passthrough`]); every other image stays PNG. Off by default: the owner's `A1835`
    /// keeps a document's bytes away from the consumer's JPEG decoder unless a person asks.
    pub jpeg_passthrough: bool,
    /// Write a solid colour the side table names as its own components under the document's own
    /// profile, section 15.2's `ContextColor`, where [`super::native`] finds it qualifies; every
    /// other colour stays the oracle's sRGB. Off by default: the owner's `A1835` keeps sRGB, which
    /// is what the screen showed, unless a person asks.
    pub native_colour: bool,
    /// Under [`Self::native_colour`], fill a glyph of a `<Glyphs>` run in section 15.2's
    /// `ContextColor` as a `<Path>` is filled, rather than in the oracle's sRGB (ADR 4725 point 1).
    /// Off by default, and no command line sets it: it exists for the probe that prints such a run
    /// to read back where its colour is lost (`print-windows`' `glyph_run_probe` example, ADR
    /// 4745), and for a consumer a printed PDF shows prints one.
    pub context_colour_in_runs: bool,
}

/// What [`PageWriter::paint_text`] decided of a colour, for the report: the profile part it went
/// under, why it stayed sRGB, or `None` where nothing marked it.
type Decided = Option<Result<usize, ColourAsSrgb>>;

/// A region the oracle drew because XPS markup could not state it (ADR 4427).
#[derive(Debug, Clone, PartialEq)]
pub struct Fallback {
    /// Which page of the job, zero-based.
    pub page: usize,
    /// The region in the page's default user space, in points.
    pub rect: Rect,
    /// The first construct inside it that forced it, by RFC 0017 §3.5's row.
    pub construct: Construct,
    /// Whether this is the whole page as one raster.
    pub whole_page: bool,
    /// Its size at the job's resolution, in pixels.
    pub pixels: u64,
    /// The bytes its PNG part costs.
    pub bytes: usize,
}

/// A written package and what of it is the oracle's raster.
#[derive(Debug, Clone)]
pub struct Written {
    /// The package: an OPC ZIP archive of XPS parts.
    pub package: Vec<u8>,
    /// Every fallback in it, in page order.
    pub fallbacks: Vec<Fallback>,
    /// How many glyphs went into runs, and which stayed paths, by reason (ADR 4480).
    pub glyphs: GlyphsAsPaths,
    /// Where the job asked for JPEGs passed through, how many were and why the rest were not
    /// (ADR 4493); empty where it did not ask.
    pub images: ImagesPassed,
    /// How many times a list's own image samples were encoded as PNG: once for each distinct
    /// image, however many times the pages paint it (ADR 4571).
    pub samples_encoded: usize,
    /// Where the job asked for native colour, how many colours went under their own profile and
    /// why the marked rest did not (ADR 4618 point 5); empty where it did not ask.
    pub colours: ColoursSent,
}

/// Why a package could not be written.
#[derive(Debug, thiserror::Error)]
pub enum WriteError {
    /// A job of no pages has nothing to print (ECMA-388 section 10.2: a fixed document holds at
    /// least one page).
    #[error("a job of no pages")]
    NoPages,
    /// A command names a clip or soft mask the list does not hold.
    #[error("page {0}: a command names a clip or mask the list does not hold")]
    Inconsistent(usize),
    /// The oracle could not draw a fallback.
    #[error("page {page}: the oracle could not draw a fallback: {reason}")]
    Raster {
        /// Which page.
        page: usize,
        /// The rasteriser's own words.
        reason: String,
    },
    /// A fallback's PNG could not be encoded.
    #[error("a PNG part could not be encoded: {0}")]
    Png(String),
    /// The archive could not be written.
    #[error(transparent)]
    Zip(#[from] ZipError),
}

/// ECMA-388 section 18.2's Table 18–1: "Total number of elements in all resource dictionaries of an
/// individual page", 10 000.
const MOST_RESOURCES: usize = 10_000;

/// Writes `pages` as one XPS package with `ticket` as its job's `PrintTicket`, as `options` asks.
///
/// # Errors
///
/// [`WriteError`]: no pages, a list naming a table entry it does not hold, a fallback the oracle
/// refused to draw, or a package past what a ZIP without ZIP64 states.
pub fn write(
    pages: &[PageToWrite<'_>],
    ticket: &Ticket,
    options: &Options,
) -> Result<Written, WriteError> {
    if pages.is_empty() {
        return Err(WriteError::NoPages);
    }
    let mut parts: Vec<(Entry, bool)> = Vec::new();
    let mut fallbacks = Vec::new();
    let mut document = format!("<FixedDocument xmlns=\"{}\">", names::NAMESPACE);
    let mut images = ImageParts::default();
    let marks: Vec<&[pdf_render::GlyphMark]> = pages.iter().map(|page| page.glyphs).collect();
    let (fonts, tables) = runs::collect(&marks);
    let mut glyphs = GlyphsAsPaths::default();
    let mut fonts_used = BTreeSet::new();
    let mut verdicts = Verdicts::new(options.jpeg_passthrough);
    let mut passed = ImagesPassed::default();
    let mut profiles = ProfileParts::default();
    let mut colours = ColoursSent::default();
    let mut page_tickets = Vec::new();
    for ((index, page), table) in pages.iter().enumerate().zip(tables) {
        let number = index.saturating_add(1);
        let written = PageWriter::page(
            index,
            page,
            (&mut images, &mut verdicts),
            table,
            &fonts.parts,
            options.native_colour.then_some(&mut profiles),
            options.context_colour_in_runs,
        )?;
        colours.native = colours.native.saturating_add(written.native);
        for (reason, count) in &written.as_srgb {
            colours.as_srgb.push((index, *reason, *count));
        }
        glyphs.in_runs = glyphs.in_runs.saturating_add(written.in_runs);
        for (reason, count) in written.as_paths {
            glyphs.as_paths.push((index, reason, count));
        }
        passed.as_jpeg = passed.as_jpeg.saturating_add(written.as_jpeg);
        for (reason, count) in written.as_png {
            passed.as_png.push((index, reason, count));
        }
        let (width, height) = page_units(page.list);
        // Writing to a `String` cannot fail.
        let _ = write!(
            document,
            "<PageContent Source=\"{}\" Width=\"{width}\" Height=\"{height}\"/>",
            names::reference(names::DOCUMENT, &names::page(number))
        );
        let mut relationships = Vec::new();
        for font in &written.fonts {
            if let Some((name, _)) = fonts.parts.get(*font) {
                relationships.push((names::REQUIRED_RESOURCE, name.clone()));
                fonts_used.insert(*font);
            }
        }
        for name in written.images {
            relationships.push((names::REQUIRED_RESOURCE, format!("/{name}")));
        }
        // [M2.10]: "The profile URI MUST be added as a Required Resource relationship to the
        // FixedPage part".
        for profile in &written.profiles {
            if let Some(name) = profiles.name(*profile) {
                relationships.push((names::REQUIRED_RESOURCE, name.to_owned()));
            }
        }
        let profile = written.device_profile.and_then(|at| profiles.name(at));
        let (relationship, ticket) = page_ticket(number, profile);
        if let Some(ticket) = ticket {
            page_tickets.push(relationship.1.clone());
            parts.push(ticket);
        }
        relationships.push(relationship);
        parts.push((
            Entry {
                name: names::page(number).trim_start_matches('/').to_owned(),
                data: written.markup.into_bytes(),
            },
            false,
        ));
        // Every page relates a ticket, its own or the empty one, so every page has the part.
        parts.push((
            Entry {
                name: names::page_relationships(number),
                data: relationships_part(&relationships).into_bytes(),
            },
            false,
        ));
        fallbacks.extend(written.fallbacks);
    }
    document.push_str("</FixedDocument>");
    let mut package = sequence_parts(*ticket, document, &page_tickets);
    package.extend(parts);
    let samples_encoded = images.samples_encoded;
    package.extend(images.entries());
    colours.profiles = profiles.len();
    package.extend(profiles.entries());
    fonts_parts(&mut package, fonts.parts, &fonts_used);
    Ok(Written {
        package: zip::write(&package)?,
        fallbacks,
        glyphs,
        images: passed,
        samples_encoded,
        colours,
    })
}

/// The parts before the pages: content types, the package's relationships, the job's ticket, the
/// sequence's relationships, the sequence, the empty ticket, the document's relationships, and the
/// fixed document.
fn sequence_parts(ticket: Ticket, document: String, page_tickets: &[String]) -> Vec<(Entry, bool)> {
    let sequence = format!(
        "<FixedDocumentSequence xmlns=\"{}\"><DocumentReference Source=\"{}\"/>\
         </FixedDocumentSequence>",
        names::NAMESPACE,
        names::reference(names::SEQUENCE, names::DOCUMENT)
    );
    vec![
        (
            part(names::CONTENT_TYPES, content_types(page_tickets)),
            false,
        ),
        (
            part(
                names::ROOT_RELATIONSHIPS,
                relationships_part(&[(names::START_PART, names::SEQUENCE.to_owned())]),
            ),
            false,
        ),
        // Section 17.1: the ticket "SHOULD be written to the package before the part to which
        // [it is] attached" \[S10.2], and the relationship attaching it before that part or close
        // to it \[S10.3], so that a consumer reading the package as it arrives has the job's
        // settings before its first page.
        (part(names::TICKET, ticket.markup()), false),
        (
            part(
                names::SEQUENCE_RELATIONSHIPS,
                relationships_part(&[(names::PRINT_TICKET, names::TICKET.to_owned())]),
            ),
            false,
        ),
        (part(names::SEQUENCE, sequence), false),
        // Section 17.1: a part for which "no `PrintTicket` settings are specified" is attached an
        // empty one, before the part or close to it \[S10.4], and section 17.1.1 shares one among
        // every part that attaches one \[S10.6]. The document states no setting; the pages that
        // state none relate the same part (ADR 4806).
        (part(names::EMPTY_TICKET, crate::ticket::empty()), false),
        (
            part(
                names::DOCUMENT_RELATIONSHIPS,
                relationships_part(&[(names::PRINT_TICKET, names::EMPTY_TICKET.to_owned())]),
            ),
            false,
        ),
        (part(names::DOCUMENT, document), false),
    ]
}

/// Each font a page names, obfuscated as its `OS/2` table's Editable `fsType` requires (section
/// 9.1.7.2's Table 9–7 \[M2.46], section 9.1.7.3; ADR 4551). A font only regions drew from is not
/// written.
fn fonts_parts(
    package: &mut Vec<(Entry, bool)>,
    fonts: Vec<(String, Vec<u8>)>,
    used: &BTreeSet<usize>,
) {
    for (index, (name, bytes)) in fonts.into_iter().enumerate() {
        if used.contains(&index) {
            package.push((
                Entry {
                    name: name.trim_start_matches('/').to_owned(),
                    data: bytes,
                },
                false,
            ));
        }
    }
}

/// Page `number`'s own ticket naming the profile part `profile` as section 15.1.7's output-ready
/// profile, and the page's relationship to it. A page-level intent may differ from page to page
/// (§14.11.5), and the Print Schema setting is page-scoped (ADR 4705); section 9.1.9 attaches at
/// most one ticket to a part \[M2.59], and a page has no other.
///
/// A page that names no device profile states no setting, and section 17.1 attaches it the empty
/// ticket \[S10.4], the one part the document shares (section 17.1.1 \[S10.6]; ADR 4806), with no
/// part of its own.
fn page_ticket(
    number: usize,
    profile: Option<&str>,
) -> ((&'static str, String), Option<(Entry, bool)>) {
    let Some(profile) = profile else {
        return ((names::PRINT_TICKET, names::EMPTY_TICKET.to_owned()), None);
    };
    let name = names::page_ticket(number);
    let entry = part(&name, crate::ticket::device_profile(profile));
    ((names::PRINT_TICKET, name), Some((entry, false)))
}

/// The one member of `set`, or `None` where it has none or several: §14.11.5 selects one intent
/// for a page, so a page names at most one device profile, and were it ever two, neither is the
/// device's.
fn the_one(set: &BTreeSet<usize>) -> Option<usize> {
    match set.len() {
        1 => set.first().copied(),
        _ => None,
    }
}

fn part(name: &str, text: String) -> Entry {
    Entry {
        name: name.trim_start_matches('/').to_owned(),
        data: text.into_bytes(),
    }
}

/// ECMA-376 Part 2's content types part: one default per extension this writer uses, and the job's
/// ticket, the empty one and each page's own by name, since `.xml` names nothing.
fn content_types(page_tickets: &[String]) -> String {
    let mut types = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\
         <Types xmlns=\"http://schemas.openxmlformats.org/package/2006/content-types\">\
         <Default Extension=\"rels\" ContentType=\"application/vnd.openxmlformats-package.relationships+xml\"/>\
         <Default Extension=\"fdseq\" ContentType=\"application/vnd.ms-package.xps-fixeddocumentsequence+xml\"/>\
         <Default Extension=\"fdoc\" ContentType=\"application/vnd.ms-package.xps-fixeddocument+xml\"/>\
         <Default Extension=\"fpage\" ContentType=\"application/vnd.ms-package.xps-fixedpage+xml\"/>\
         <Default Extension=\"png\" ContentType=\"image/png\"/>\
         <Default Extension=\"jpg\" ContentType=\"image/jpeg\"/>\
         <Default Extension=\"{}\" ContentType=\"{}\"/>\
         <Default Extension=\"{}\" ContentType=\"{}\"/>\
         <Override PartName=\"{}\" ContentType=\"{TICKET_TYPE}\"/>\
         <Override PartName=\"{}\" ContentType=\"{TICKET_TYPE}\"/>",
        names::FONT_EXTENSION,
        names::OBFUSCATED_FONT,
        native::PROFILE_EXTENSION,
        native::PROFILE_CONTENT_TYPE,
        names::TICKET,
        names::EMPTY_TICKET
    );
    for ticket in page_tickets {
        let _ = write!(
            types,
            "<Override PartName=\"{ticket}\" ContentType=\"{TICKET_TYPE}\"/>"
        );
    }
    types.push_str("</Types>");
    types
}

/// A `PrintTicket` part's content type (ECMA-388 Annex's content-type table).
const TICKET_TYPE: &str = "application/vnd.ms-printing.printticket+xml";

fn relationships_part(relationships: &[(&str, String)]) -> String {
    let mut out = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\
         <Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">",
    );
    for (index, (kind, target)) in relationships.iter().enumerate() {
        let _ = write!(
            out,
            "<Relationship Id=\"R{index}\" Type=\"{kind}\" Target=\"{target}\"/>"
        );
    }
    out.push_str("</Relationships>");
    out
}

/// The page's size in section 10.3's units, 1/96 inch, as `f64` so that the reader's conversion
/// back to points returns the list's `f32` exactly.
fn page_units(list: &DisplayList) -> (f64, f64) {
    (
        f64::from(list.page_size.width) * names::UNITS_PER_POINT,
        f64::from(list.page_size.height) * names::UNITS_PER_POINT,
    )
}

/// Section 10.3.2's `ContentBox` of a page `width` by `height` units: "the area of the page that
/// contains imageable content", whose statement is "RECOMMENDED" \[S3.1] (ADR 4807).
///
/// The imageable content is what §14.11.2.1's boundary — the list's content clip, which the root
/// canvas clips to — admits, so the box is that boundary within the page, in 1/96 inch from the
/// page's top left. Where the boundary covers the page, or admits nothing of it, the box is the
/// default, `0,0,Width,Height`, written in the page's own numbers so that it is exactly the page.
///
/// \[M3.11] to \[M3.14] hold by construction: the origin is at least zero and less than the page's
/// size, and an extent is the far edge less the origin, the far edge at most the page's, in the
/// double precision the check `ContentWidth ≤ Width − ContentOriginX` is made in; rounding is
/// monotone, so the extent is at most what the check computes. A consumer that broke that by
/// computing in less would ignore the box for the default \[S3.3], which is the page itself, so no
/// box written here moves a mark.
fn content_box(list: &DisplayList, width: f64, height: f64) -> String {
    let whole = format!("0,0,{width},{height}");
    let Some(clip) = list.content_clip() else {
        return whole;
    };
    let scale = names::UNITS_PER_POINT;
    let page_height = f64::from(list.page_size.height);
    // The list's space is y-up from the page's bottom left; the page's is y-down from its top left.
    let left = (f64::from(clip.min.x) * scale).max(0.0);
    let top = ((page_height - f64::from(clip.max.y)) * scale).max(0.0);
    let right = (f64::from(clip.max.x) * scale).min(width);
    let bottom = ((page_height - f64::from(clip.min.y)) * scale).min(height);
    let admits = left < right && top < bottom && left < width && top < height;
    let covers = left <= 0.0 && top <= 0.0 && right >= width && bottom >= height;
    if !admits || covers {
        return whole;
    }
    format!("{left},{top},{},{}", right - left, bottom - top)
}

/// The job's image parts, one for each distinct image whatever the pages that paint it (ADR 4511).
///
/// An image is its part's bytes — the PNG of the samples the oracle places, or the document's own
/// codestream — so two uses are one part exactly where they would write the same bytes. The digest
/// is `DefaultHasher::new`'s, whose keys are fixed, and a digest's parts are compared byte for byte.
///
/// A list's own samples are also keyed before they are encoded (ADR 4571): by the `Arc` they are
/// shared through, and then by their content, so an image the pages paint again names its part
/// without a second PNG encoding. The PNG encoder is a function of the samples and their size
/// alone, so samples that compare equal would have written the same bytes and the same part.
#[derive(Default)]
struct ImageParts {
    parts: Vec<(String, Vec<u8>)>,
    by_digest: HashMap<u64, Vec<usize>>,
    by_samples: SamplesKey,
    /// [`Written::samples_encoded`].
    samples_encoded: usize,
}

/// A list's own samples and the PNG part each was written as.
///
/// Every `Arc` keyed by its address is held here, so the address cannot be reused by another
/// allocation while the table lives; the lists hold the same samples for the whole write, so this
/// keeps nothing alive that would not be.
#[derive(Default)]
struct SamplesKey {
    /// The samples' address, width and height to their part.
    by_identity: HashMap<(usize, u32, u32), usize>,
    /// A fixed-key digest of width, height and samples to the samples written with it.
    by_content: HashMap<u64, Vec<SamplesPart>>,
    /// Each `Arc` found by content under another address, held for its address.
    held: Vec<Arc<[u8]>>,
}

/// One list's samples written as a PNG part.
struct SamplesPart {
    width: u32,
    height: u32,
    samples: Arc<[u8]>,
    part: usize,
}

impl SamplesKey {
    fn identity(image: &Image) -> (usize, u32, u32) {
        (
            Arc::as_ptr(&image.data).cast::<u8>() as usize,
            image.width,
            image.height,
        )
    }

    /// The part already written for `image`'s samples, by identity and then by content; else the
    /// content's digest, which [`Self::record`] files a new part under.
    fn find(&mut self, image: &Image) -> Result<usize, u64> {
        let identity = Self::identity(image);
        if let Some(&part) = self.by_identity.get(&identity) {
            return Ok(part);
        }
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        (image.width, image.height).hash(&mut hasher);
        image.data.hash(&mut hasher);
        let digest = hasher.finish();
        let found = self.by_content.get(&digest).and_then(|bucket| {
            bucket.iter().find(|entry| {
                entry.width == image.width
                    && entry.height == image.height
                    && *entry.samples == *image.data
            })
        });
        let Some(part) = found.map(|entry| entry.part) else {
            return Err(digest);
        };
        self.held.push(Arc::clone(&image.data));
        self.by_identity.insert(identity, part);
        Ok(part)
    }

    /// Files `image`'s samples under `digest` as written to `part`.
    fn record(&mut self, image: &Image, digest: u64, part: usize) {
        self.by_content
            .entry(digest)
            .or_default()
            .push(SamplesPart {
                width: image.width,
                height: image.height,
                samples: Arc::clone(&image.data),
                part,
            });
        self.by_identity.insert(Self::identity(image), part);
    }

    /// Forgets the parts made since there were `count`.
    fn truncate(&mut self, count: usize) {
        for bucket in self.by_content.values_mut() {
            bucket.retain(|entry| entry.part < count);
        }
        self.by_identity.retain(|_, part| *part < count);
    }
}

impl ImageParts {
    /// The PNG part of a list's own samples, encoded only where no part holds them yet.
    fn png_of_samples(&mut self, image: &Image) -> Result<String, WriteError> {
        let found = self.by_samples.find(image);
        if let Ok(part) = found
            && let Some((name, _)) = self.parts.get(part)
        {
            return Ok(name.clone());
        }
        let png = encode(image)?;
        self.samples_encoded = self.samples_encoded.saturating_add(1);
        let (part, name) = self.part_for(png, ImagePart::Png);
        if let Err(digest) = found {
            self.by_samples.record(image, digest, part);
        }
        Ok(name)
    }

    /// The part holding `bytes`, made where none does yet.
    fn name_for(&mut self, bytes: Vec<u8>, kind: ImagePart) -> String {
        self.part_for(bytes, kind).1
    }

    /// The part holding `bytes`, its index and its name, made where none does yet.
    fn part_for(&mut self, bytes: Vec<u8>, kind: ImagePart) -> (usize, String) {
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        bytes.hash(&mut hasher);
        let digest = hasher.finish();
        let known = self.by_digest.entry(digest).or_default();
        if let Some(found) = known.iter().find_map(|index| {
            self.parts
                .get(*index)
                .filter(|(_, data)| *data == bytes)
                .map(|(name, _)| (*index, name.clone()))
        }) {
            return found;
        }
        let index = self.parts.len();
        let name = match kind {
            ImagePart::Png => names::image(index),
            ImagePart::Jpeg => names::jpeg_image(index),
        };
        known.push(index);
        self.parts.push((name.clone(), bytes));
        (index, name)
    }

    /// The parts as the package's entries, in the order they were made.
    fn entries(self) -> impl Iterator<Item = (Entry, bool)> {
        self.parts
            .into_iter()
            .map(|(name, data)| (Entry { name, data }, true))
    }

    /// Forgets the parts made since there were `count`: a page that became one raster.
    fn truncate(&mut self, count: usize) {
        self.parts.truncate(count);
        self.by_samples.truncate(count);
        for indices in self.by_digest.values_mut() {
            indices.retain(|index| *index < count);
        }
    }
}

/// One page's markup, the image parts it names and its fallbacks.
struct WrittenPage {
    markup: String,
    images: Vec<String>,
    fallbacks: Vec<Fallback>,
    /// The job's fonts its runs name.
    fonts: BTreeSet<usize>,
    in_runs: usize,
    as_paths: Vec<(GlyphAsPath, usize)>,
    as_jpeg: usize,
    as_png: Vec<(ImageAsPng, usize)>,
    /// The job's profile parts its colours name.
    profiles: BTreeSet<usize>,
    /// The profile part of the output intent its `DeviceCMYK` colours were written under, which
    /// its own `PrintTicket` names (ADR 4705).
    device_profile: Option<usize>,
    native: usize,
    as_srgb: Vec<(ColourAsSrgb, usize)>,
}

/// What a run of the top-level commands becomes.
enum Item {
    /// The command at this index, as markup.
    Vector(usize),
    /// The oracle's raster of everything through `last`, over `pixels` (device x0, y0, x1, y1).
    Region {
        last: usize,
        construct: Construct,
        pixels: [u32; 4],
    },
}

/// A geometry the page states once in its resource dictionary.
#[derive(Clone, PartialEq)]
struct Shared {
    path: Arc<Path>,
    rule: FillRule,
    uses: usize,
    key: Option<usize>,
}

/// Which image writer an image part comes from.
#[derive(Debug, Clone, Copy)]
enum ImagePart {
    /// Section 9.1.5.2's PNG of the oracle's samples (ADR 4426 point 2).
    Png,
    /// Section 9.1.5.1's JPEG, the document's codestream (ADR 4493).
    Jpeg,
}

struct PageWriter<'a> {
    index: usize,
    list: &'a DisplayList,
    target: TargetSpec,
    out: String,
    images: Vec<String>,
    image_parts: &'a mut ImageParts,
    verdicts: &'a mut Verdicts,
    image_marks: &'a [pdf_render::ImageMark],
    as_jpeg: usize,
    as_png: Vec<ImageAsPng>,
    fallbacks: Vec<Fallback>,
    shared: HashMap<u64, Vec<Shared>>,
    elements: usize,
    table: PageGlyphs,
    font_parts: &'a [(String, Vec<u8>)],
    run: Option<Run>,
    fonts: BTreeSet<usize>,
    in_runs: usize,
    /// The job's profile parts, where it asked for native colour.
    profile_parts: Option<&'a mut ProfileParts>,
    colours: PageColours<'a>,
    /// The profile parts this page's colours name.
    profiles: BTreeSet<usize>,
    /// Of those, the ones a mark names as its output intent's (§14.11.5, ADR 4665).
    device_profiles: BTreeSet<usize>,
    native: usize,
    as_srgb: Vec<ColourAsSrgb>,
    /// How many enclosing scopes compose what is written in them: group canvases below an opacity
    /// of one, and opacity masks.
    composed: usize,
    /// [`Options::context_colour_in_runs`].
    context_colour_in_runs: bool,
}

impl<'a> PageWriter<'a> {
    fn page(
        index: usize,
        page: &PageToWrite<'a>,
        (image_parts, verdicts): (&'a mut ImageParts, &'a mut Verdicts),
        table: PageGlyphs,
        font_parts: &'a [(String, Vec<u8>)],
        profile_parts: Option<&'a mut ProfileParts>,
        context_colour_in_runs: bool,
    ) -> Result<WrittenPage, WriteError> {
        let first_image = image_parts.parts.len();
        let first_profile = profile_parts.as_ref().map_or(0, |parts| parts.len());
        let colours = if profile_parts.is_some() {
            PageColours::new(page.colours)
        } else {
            PageColours::default()
        };
        let mut writer = PageWriter {
            index,
            list: page.list,
            target: page.target,
            out: String::new(),
            images: Vec::new(),
            image_parts,
            verdicts,
            image_marks: page.images,
            as_jpeg: 0,
            as_png: Vec::new(),
            fallbacks: Vec::new(),
            shared: HashMap::new(),
            elements: 0,
            table,
            font_parts,
            run: None,
            fonts: BTreeSet::new(),
            in_runs: 0,
            profile_parts,
            colours,
            profiles: BTreeSet::new(),
            device_profiles: BTreeSet::new(),
            native: 0,
            as_srgb: Vec::new(),
            composed: 0,
            context_colour_in_runs,
        };
        let plan = match classify::page_state(page.list) {
            Some(construct) => Err(construct),
            None => writer.plan(&BTreeSet::new()),
        };
        let refused = match plan {
            Ok(plan) => {
                writer.vector_page_within_its_elements(&plan, (first_image, first_profile))?
            }
            Err(construct) => Some(construct),
        };
        if let Some(construct) = refused {
            writer.start_again((first_image, first_profile));
            writer.whole_page(construct)?;
        }
        let mut as_paths = tally(&writer.table.refused);
        let unwritten = writer
            .table
            .named
            .saturating_sub(writer.table.refused.len())
            .saturating_sub(writer.in_runs);
        if unwritten > 0 {
            as_paths.insert(GlyphAsPath::NotAGlyphFill, unwritten);
        }
        let mut as_srgb = tally(&writer.as_srgb);
        let unwritten = writer
            .colours
            .named
            .saturating_sub(writer.native)
            .saturating_sub(writer.as_srgb.len());
        if unwritten > 0 {
            as_srgb.insert(ColourAsSrgb::NotWritten, unwritten);
        }
        Ok(WrittenPage {
            device_profile: the_one(&writer.device_profiles),
            profiles: writer.profiles,
            native: writer.native,
            as_srgb: as_srgb.into_iter().collect(),
            markup: writer.out,
            images: writer.images,
            fallbacks: writer.fallbacks,
            fonts: writer.fonts,
            in_runs: writer.in_runs,
            as_paths: as_paths.into_iter().collect(),
            as_jpeg: writer.as_jpeg,
            as_png: tally(&writer.as_png).into_iter().collect(),
        })
    }

    /// Forgets everything the page's markup wrote, from the job's first image and profile parts of
    /// this page on, so that it can be written again.
    fn start_again(&mut self, (first_image, first_profile): (usize, usize)) {
        self.image_parts.truncate(first_image);
        self.images.clear();
        self.as_jpeg = 0;
        self.as_png.clear();
        self.fallbacks.clear();
        self.shared.clear();
        self.elements = 0;
        self.run = None;
        self.fonts.clear();
        self.in_runs = 0;
        if let Some(parts) = self.profile_parts.as_mut() {
            parts.truncate(first_profile);
        }
        self.profiles.clear();
        self.device_profiles.clear();
        self.native = 0;
        self.as_srgb.clear();
        self.out.clear();
    }

    /// Writes the page from `plan`, within section 18.2's Table 18–1 "Total number of elements per
    /// page". Where the markup passes it and the page's meshes carry the excess, the largest meshes
    /// become their regions, one by one, until the rest holds, and the page is written again (ADR
    /// 4878): each mesh then keeps the markup the rest of its page leaves it. `Some` where the page
    /// must be one raster: the page past the count without its meshes, or past half its area in
    /// regions once they are given up.
    fn vector_page_within_its_elements(
        &mut self,
        plan: &[Item],
        first: (usize, usize),
    ) -> Result<Option<Construct>, WriteError> {
        // A page written twice reads its glyph table twice, and the first write takes from it.
        let table = self.table.clone();
        if self.vector_page(plan)? {
            return Ok(None);
        }
        let context = classify::Context {
            list: self.list,
            target: self.target,
        };
        let mut meshes: Vec<(usize, usize)> = plan
            .iter()
            .filter_map(|item| match item {
                Item::Vector(index) => self
                    .list
                    .commands()
                    .get(*index)
                    .map(|command| (context.mesh_elements(command), *index)),
                Item::Region { .. } => None,
            })
            .filter(|(elements, _)| *elements > 0)
            .collect();
        meshes.sort_unstable_by(|a, b| b.cmp(a));
        let mut left = self.elements;
        let mut given_up = BTreeSet::new();
        for (elements, index) in meshes {
            if left <= MOST_ELEMENTS {
                break;
            }
            given_up.insert(index);
            left = left.saturating_sub(elements);
        }
        if given_up.is_empty() || left > MOST_ELEMENTS {
            return Ok(Some(Construct::PastTheLimits));
        }
        let plan = match self.plan(&given_up) {
            Ok(plan) => plan,
            Err(construct) => return Ok(Some(construct)),
        };
        self.start_again(first);
        self.table = table;
        Ok((!self.vector_page(&plan)?).then_some(Construct::PastTheLimits))
    }

    /// The top-level commands as vectors and regions, or the construct that makes the whole page
    /// one raster because its regions cover more than half of it (ADR 4427 point 1). Each command
    /// `given_up` names is a mesh's region (ADR 4878).
    fn plan(&self, given_up: &BTreeSet<usize>) -> Result<Vec<Item>, Construct> {
        let context = classify::Context {
            list: self.list,
            target: self.target,
        };
        let mut plan: Vec<Item> = Vec::new();
        let mut covered = 0_u64;
        for (index, command) in self.list.commands().iter().enumerate() {
            let found = if given_up.contains(&index) {
                Some(Construct::Shading)
            } else {
                context.fallback(command, 1)
            };
            let Some(construct) = found else {
                plan.push(Item::Vector(index));
                continue;
            };
            let bounds = self.device_bounds(command);
            if let Some(Item::Region { last, pixels, .. }) = plan.last_mut()
                && last.checked_add(1) == Some(index)
            {
                *last = index;
                *pixels = union(*pixels, bounds);
                continue;
            }
            plan.push(Item::Region {
                last: index,
                construct,
                pixels: bounds,
            });
        }
        for item in &plan {
            if let Item::Region { pixels, .. } = item {
                covered = covered.saturating_add(area(*pixels));
            }
        }
        let page = u64::from(self.target.width).saturating_mul(u64::from(self.target.height));
        if covered.saturating_mul(2) > page {
            let construct = plan.iter().find_map(|item| match item {
                Item::Region { construct, .. } => Some(*construct),
                Item::Vector(_) => None,
            });
            return Err(construct.unwrap_or(Construct::PastTheLimits));
        }
        Ok(plan)
    }

    /// The command's extent in the job's pixels, a pixel wider on each side for anti-aliasing,
    /// clamped to the raster; the whole raster where the command cannot say.
    fn device_bounds(&self, command: &Command) -> [u32; 4] {
        let whole = [0, 0, self.target.width, self.target.height];
        let Some(rect) = classify::extent(command, self.target.transform) else {
            return whole;
        };
        let clamp = |value: f32, most: u32| -> u32 {
            let value = value.clamp(0.0, float(most));
            // In 0..=most after the clamp, and `most` is a raster extent below 2^24.
            #[expect(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "clamped to 0..=most above"
            )]
            let pixels = value as u32;
            pixels
        };
        [
            clamp((rect.min.x - 1.0).floor(), self.target.width),
            clamp((rect.min.y - 1.0).floor(), self.target.height),
            clamp((rect.max.x + 1.0).ceil(), self.target.width),
            clamp((rect.max.y + 1.0).ceil(), self.target.height),
        ]
    }

    /// Writes the page from its plan; `false` where the markup passed section 18.2's element count
    /// and the page must be one raster instead.
    fn vector_page(&mut self, plan: &[Item]) -> Result<bool, WriteError> {
        for item in plan {
            if let Item::Vector(index) = item
                && let Some(command) = self.list.commands().get(*index)
            {
                self.count_geometry(command);
            }
        }
        self.assign_keys();
        let (width, height) = page_units(self.list);
        self.open_page(width, height);
        self.write_resources();
        self.open_root(height);
        let mut stack: Vec<Link> = Vec::new();
        for item in plan {
            match item {
                Item::Vector(index) => {
                    if let Some(command) = self.list.commands().get(*index) {
                        self.command(command, &mut stack)?;
                    }
                }
                Item::Region {
                    last,
                    construct,
                    pixels,
                } => {
                    self.close_clips(&mut stack, 0);
                    self.region(*last, *construct, *pixels, false)?;
                }
            }
        }
        self.close_clips(&mut stack, 0);
        self.out.push_str("</Canvas></FixedPage>");
        Ok(self.elements <= MOST_ELEMENTS)
    }

    /// The whole page as one raster.
    fn whole_page(&mut self, construct: Construct) -> Result<(), WriteError> {
        let (width, height) = page_units(self.list);
        self.open_page(width, height);
        self.open_root(height);
        let last = self.list.commands().len().saturating_sub(1);
        let pixels = [0, 0, self.target.width, self.target.height];
        self.region(last, construct, pixels, true)?;
        self.out.push_str("</Canvas></FixedPage>");
        Ok(())
    }

    fn open_page(&mut self, width: f64, height: f64) {
        let _ = write!(
            self.out,
            "<FixedPage xmlns=\"{}\" xmlns:x=\"{}\" xml:lang=\"und\" Width=\"{width}\" Height=\"{height}\" \
             ContentBox=\"{}\">",
            names::NAMESPACE,
            names::KEY_NAMESPACE,
            content_box(self.list, width, height)
        );
        self.elements = self.elements.saturating_add(1);
    }

    /// The root canvas: the list's space into page units, and the content clip.
    fn open_root(&mut self, height: f64) {
        let scale = names::UNITS_PER_POINT;
        let _ = write!(
            self.out,
            "<Canvas RenderTransform=\"{scale},0,0,{},0,{height}\">",
            -scale
        );
        self.elements = self.elements.saturating_add(1);
        if let Some(clip) = self.list.content_clip() {
            let mut path = Path::new();
            path.push(PathCommand::MoveTo(clip.min));
            path.push(PathCommand::LineTo(Point::new(clip.max.x, clip.min.y)));
            path.push(PathCommand::LineTo(clip.max));
            path.push(PathCommand::LineTo(Point::new(clip.min.x, clip.max.y)));
            path.push(PathCommand::Close);
            let _ = write!(
                self.out,
                "<Canvas.Clip><PathGeometry Figures=\"{}\"/></Canvas.Clip>",
                path_data(&path, None)
            );
            self.elements = self.elements.saturating_add(1);
        }
    }

    /// Counts each path's uses, so that one drawn twice becomes a resource.
    fn count_geometry(&mut self, command: &Command) {
        if let Some(mask) = command.mask().and_then(|id| self.list.soft_mask(id)) {
            for inner in &mask.commands {
                self.count_geometry(inner);
            }
        }
        match command {
            // A glyph a run carries is no geometry of the page's.
            Command::Fill { .. } if self.table.glyph_of(command, true).is_some() => {}
            // A path written as other figures (`figures`) is no geometry to share.
            Command::Fill {
                path, fill_rule, ..
            } if !path.collapses() => self.note(path, *fill_rule),
            Command::Stroke { path, stroke, .. }
                if figures::stroked(path, stroke.cap, stroke.width).is_none() =>
            {
                self.note(path, FillRule::EvenOdd);
            }
            Command::Group { commands, .. } => {
                for inner in commands {
                    self.count_geometry(inner);
                }
            }
            Command::Shaped { object, .. } => self.count_geometry(object),
            _ => {}
        }
    }

    fn note(&mut self, path: &Arc<Path>, rule: FillRule) {
        let entries = self.shared.entry(digest(path)).or_default();
        if let Some(found) = entries
            .iter_mut()
            .find(|entry| entry.rule == rule && *entry.path == **path)
        {
            found.uses = found.uses.saturating_add(1);
        } else {
            entries.push(Shared {
                path: Arc::clone(path),
                rule,
                uses: 1,
                key: None,
            });
        }
    }

    fn assign_keys(&mut self) {
        let mut next = 0_usize;
        let mut buckets: Vec<(&u64, &mut Vec<Shared>)> = self.shared.iter_mut().collect();
        // A total order, so that the same list writes the same bytes: the map's own order is
        // seeded afresh for every map, and two outlines of one length used to fall in it
        // (ADR 4510). The digest is `DefaultHasher::new`'s, whose keys are fixed.
        buckets.sort_by_key(|(digest, bucket)| {
            (
                bucket.first().map(|entry| entry.path.commands().len()),
                **digest,
            )
        });
        for (_, bucket) in buckets {
            for entry in bucket.iter_mut() {
                if entry.uses > 1 && next < MOST_RESOURCES {
                    entry.key = Some(next);
                    next = next.saturating_add(1);
                }
            }
        }
    }

    fn write_resources(&mut self) {
        let mut keyed: Vec<(usize, String)> = self
            .shared
            .values()
            .flatten()
            .filter_map(|entry| {
                entry.key.map(|key| {
                    (
                        key,
                        format!(
                            "<PathGeometry x:Key=\"P{key}\" FillRule=\"{}\" Figures=\"{}\"/>",
                            fill_rule_name(entry.rule),
                            path_data(&entry.path, None)
                        ),
                    )
                })
            })
            .collect();
        if keyed.is_empty() {
            return;
        }
        keyed.sort_by_key(|(key, _)| *key);
        self.out
            .push_str("<FixedPage.Resources><ResourceDictionary>");
        for (_, markup) in &keyed {
            self.out.push_str(markup);
        }
        self.out
            .push_str("</ResourceDictionary></FixedPage.Resources>");
        self.elements = self.elements.saturating_add(keyed.len().saturating_add(2));
    }

    /// The `Data` of a path: its resource where it has one, else the geometry inline.
    fn data(&self, path: &Arc<Path>, rule: FillRule, inline_rule: Option<FillRule>) -> String {
        let key = self.shared.get(&digest(path)).and_then(|bucket| {
            bucket
                .iter()
                .find(|entry| entry.rule == rule && *entry.path == **path)
                .and_then(|entry| entry.key)
        });
        match key {
            Some(key) => format!("{{StaticResource P{key}}}"),
            None => path_data(path, inline_rule),
        }
    }

    /// The `Data` of each `<Path>` a fill is written as: its geometry, or where a subpath
    /// collapses under the job's pixels, the subpaths that enclose an area under the command's
    /// rule and §10.7.4's marks under the non-zero rule (`figures::filled`, ADR 4781). Each beyond
    /// the first is counted as an element here.
    fn fill_data(&mut self, path: &Arc<Path>, transform: Transform, rule: FillRule) -> Vec<String> {
        let Some(split) = figures::filled(path, transform.then(self.target.transform)) else {
            return vec![self.data(path, rule, Some(rule))];
        };
        let data: Vec<String> = [(&split.filled, rule), (&split.marks, FillRule::NonZero)]
            .into_iter()
            .filter(|(figures, _)| !figures.is_empty())
            .map(|(figures, rule)| path_data(figures, Some(rule)))
            .collect();
        self.elements = self.elements.saturating_add(data.len().saturating_sub(1));
        data
    }

    /// Writes one command inside the clip canvases `stack` holds open in the current scope.
    fn command(&mut self, command: &Command, stack: &mut Vec<Link>) -> Result<(), WriteError> {
        let clip = classify::blit_clip(self.list, self.target.transform, command);
        let chain = classify::links(self.list, self.target.transform, clip)
            .ok_or(WriteError::Inconsistent(self.index))?;
        if self.admits_nothing(clip) {
            // Nothing passes an empty clip, so nothing is written for it.
            return Ok(());
        }
        let glyph = self.table.glyph_of(command, false);
        if let Some(glyph) = glyph.as_ref()
            && stack.as_slice() == chain.as_slice()
            && self.run.is_some()
            && let Some((fill, alpha, colour)) = self.run_fill(command)
        {
            let scale = f64::from(self.target.transform.max_stretch());
            if let Some(run) = self.run.as_mut()
                && run
                    .extend(glyph.clone(), command, (&fill, alpha), scale)
                    .is_ok()
            {
                self.note_colour(colour);
                if fill == RunFill::Unpainted {
                    self.element(command)?;
                }
                return Ok(());
            }
        }
        self.flush_run();
        let shared = stack
            .iter()
            .zip(&chain)
            .take_while(|(open, wanted)| open == wanted)
            .count();
        self.close_clips(stack, shared);
        for link in chain.iter().skip(shared) {
            self.open_clip(link.written)?;
            stack.push(*link);
        }
        if let Some(glyph) = glyph
            && let Command::Fill { transform, .. } = command
            && runs::run_space(*transform).is_some()
            && let Some((fill, alpha, colour)) = self.run_fill(command)
        {
            let painted_by_path = fill == RunFill::Unpainted;
            if let Some(run) = Run::start(glyph, command, fill, alpha) {
                self.note_colour(colour);
                self.run = Some(run);
                if painted_by_path {
                    self.element(command)?;
                }
                return Ok(());
            }
        }
        if let Command::Group {
            commands,
            alpha,
            mask,
            ..
        } = command
        {
            let _ = write!(self.out, "<Canvas Opacity=\"{alpha}\">");
            self.elements = self.elements.saturating_add(1);
            if let Some(mask) = mask {
                self.mask(*mask)?;
            }
            let composes = *alpha < 1.0 || mask.is_some();
            self.composed = self.composed.saturating_add(usize::from(composes));
            self.scope(commands)?;
            self.composed = self.composed.saturating_sub(usize::from(composes));
            self.out.push_str("</Canvas>");
            return Ok(());
        }
        if let Command::Shaped { object, .. } = command {
            return self.command(object, stack);
        }
        let masked = command.mask();
        if let Some(mask) = masked {
            self.out.push_str("<Canvas>");
            self.elements = self.elements.saturating_add(1);
            self.mask(mask)?;
        }
        self.element(command)?;
        if masked.is_some() {
            self.out.push_str("</Canvas>");
        }
        Ok(())
    }

    /// Commands in a scope of their own: a group's elements, or a mask's.
    fn scope(&mut self, commands: &[Command]) -> Result<(), WriteError> {
        let mut stack = Vec::new();
        for command in commands {
            self.command(command, &mut stack)?;
        }
        self.close_clips(&mut stack, 0);
        Ok(())
    }

    /// The part name of the page being written, which its markup's references are relative to.
    fn part_name(&self) -> String {
        names::page(self.index.saturating_add(1))
    }

    /// Writes the run being gathered, if any, as a `<Glyphs>` element.
    fn flush_run(&mut self) {
        let Some(run) = self.run.take() else {
            return;
        };
        // The run's font is an index `runs::collect` gave out of this same list, so it is
        // always there.
        let Some((part, _)) = self.font_parts.get(run.font()) else {
            return;
        };
        let reference = names::reference(&self.part_name(), part);
        self.out.push_str(&run.markup(&reference));
        self.elements = self.elements.saturating_add(1);
        self.in_runs = self.in_runs.saturating_add(run.len());
        self.fonts.insert(run.font());
    }

    /// Whether the chain ending at `clip` admits no point: one of its clips is empty.
    fn admits_nothing(&self, clip: Option<ClipId>) -> bool {
        let mut at = clip;
        while let Some(id) = at {
            let Some(link) = self.list.clip(id) else {
                return false;
            };
            if link.admits_nothing() {
                return true;
            }
            at = link.parent;
        }
        false
    }

    fn open_clip(&mut self, id: ClipId) -> Result<(), WriteError> {
        let clip = self
            .list
            .clip(id)
            .ok_or(WriteError::Inconsistent(self.index))?;
        let _ = write!(
            self.out,
            "<Canvas><Canvas.Clip><PathGeometry FillRule=\"{}\" Transform=\"{}\" Figures=\"{}\"/></Canvas.Clip>",
            fill_rule_name(clip.fill_rule),
            matrix(clip.transform),
            path_data(&clip.path, None)
        );
        self.elements = self.elements.saturating_add(3);
        Ok(())
    }

    fn close_clips(&mut self, stack: &mut Vec<Link>, keep: usize) {
        self.flush_run();
        while stack.len() > keep {
            stack.pop();
            self.out.push_str("</Canvas>");
        }
    }

    /// An alpha soft mask as the enclosing canvas's `OpacityMask`: a visual brush of its commands,
    /// mapped one to one onto the page (sections 13.4.1, 13.8).
    fn mask(&mut self, id: SoftMaskId) -> Result<(), WriteError> {
        let mask = self
            .list
            .soft_mask(id)
            .ok_or(WriteError::Inconsistent(self.index))?;
        let size = self.list.page_size;
        let box_ = format!("0,0,{},{}", size.width, size.height);
        let _ = write!(
            self.out,
            "<Canvas.OpacityMask><VisualBrush Viewbox=\"{box_}\" ViewboxUnits=\"Absolute\" \
             Viewport=\"{box_}\" ViewportUnits=\"Absolute\" TileMode=\"None\"><VisualBrush.Visual><Canvas>"
        );
        self.elements = self.elements.saturating_add(4);
        let commands = mask.commands.clone();
        self.composed = self.composed.saturating_add(1);
        self.scope(&commands)?;
        self.composed = self.composed.saturating_sub(1);
        self.out
            .push_str("</Canvas></VisualBrush.Visual></VisualBrush></Canvas.OpacityMask>");
        Ok(())
    }

    /// A fill, a stroke or an image as a `<Path>`.
    fn element(&mut self, command: &Command) -> Result<(), WriteError> {
        self.elements = self.elements.saturating_add(1);
        match command {
            Command::Fill {
                path,
                transform,
                fill_rule,
                paint: Paint::Solid(color),
                ..
            } => {
                if path.commands().is_empty() {
                    return Ok(());
                }
                let (fill, native) = self.paint_text(command, false);
                self.note_colour(native);
                let alpha = color.a;
                for data in self.fill_data(path, *transform, *fill_rule) {
                    let _ = write!(self.out, "<Path Data=\"{data}\" Fill=\"{fill}\"");
                    self.opacity_and_transform(alpha, *transform);
                    self.out.push_str("/>");
                }
            }
            // §8.7.4.5.3 and §8.7.4.5.4 as gradient brushes (ADR 4509); the classification
            // admitted this one, so the brush exists.
            Command::Fill {
                path,
                transform,
                fill_rule,
                paint: Paint::Shading(shading),
                ..
            } => {
                if path.commands().is_empty() {
                    return Ok(());
                }
                let brush = super::markup::in_element_space(shading, *transform)
                    .ok_or(WriteError::Inconsistent(self.index))
                    .and_then(|placed| {
                        super::gradient::brush(&placed, *transform, self.target.transform)
                            .map_err(|_| WriteError::Inconsistent(self.index))
                    })?;
                for data in self.fill_data(path, *transform, *fill_rule) {
                    let _ = write!(self.out, "<Path Data=\"{data}\"");
                    self.opacity_and_transform(brush.alpha, *transform);
                    self.out.push_str("><Path.Fill>");
                    self.out.push_str(&brush.markup);
                    self.out.push_str("</Path.Fill></Path>");
                    self.elements = self.elements.saturating_add(brush.elements);
                }
            }
            Command::Stroke {
                path,
                transform,
                stroke,
                paint: Paint::Solid(color),
                ..
            } => {
                if path.commands().is_empty() {
                    return Ok(());
                }
                self.stroke_element(command, path, *transform, stroke, color.a);
            }
            Command::Image {
                image: ImageSource::Decoded(image),
                transform,
                alpha,
                ..
            } => {
                let placement = transform.then(self.target.transform);
                if classify::by_centres(image, placement) {
                    self.png_for(ImageAsPng::ByCentres);
                    return self.image_by_centres(image, *transform, *alpha);
                }
                // More samples than the job has pixels for are the oracle's reduction of them
                // first (ADR 4471): the samples the oracle filters, and no more than the printer
                // places.
                let reduced = image.area_averaged(placement);
                if reduced.is_some() {
                    self.png_for(ImageAsPng::Reduced);
                } else if self.verdicts.asked() {
                    match self.verdicts.of(image, self.image_marks) {
                        Ok(passed) => {
                            self.as_jpeg = self.as_jpeg.saturating_add(1);
                            self.jpeg_path(&passed, *transform, *alpha);
                            return Ok(());
                        }
                        Err(reason) => self.as_png.push(reason),
                    }
                }
                // The list's own samples are keyed before they are encoded (ADR 4571); a
                // reduction is this placement's, and is found by its PNG's bytes (ADR 4511).
                let name = match &reduced {
                    Some(reduced) => self.image_parts.name_for(encode(reduced)?, ImagePart::Png),
                    None => self.image_parts.png_of_samples(image)?,
                };
                let image = reduced.as_ref().unwrap_or(image);
                let viewbox = (f64::from(image.width), f64::from(image.height));
                self.image_path(name, viewbox, *transform, *alpha);
            }
            // The classification sent every other construct to a region.
            _ => return Err(WriteError::Inconsistent(self.index)),
        }
        Ok(())
    }

    /// A solid stroke as the `<Path>` elements `figures::stroked` makes of it (ADRs 4782, 4783).
    fn stroke_element(
        &mut self,
        command: &Command,
        path: &Arc<Path>,
        transform: Transform,
        stroke: &Stroke,
        alpha: f32,
    ) {
        let (fill, native) = self.paint_text(command, false);
        self.note_colour(native);
        let Some(written) = figures::stroked(path, stroke.cap, stroke.width) else {
            let data = self.data(path, FillRule::EvenOdd, None);
            let _ = write!(self.out, "<Path Data=\"{data}\" Stroke=\"{fill}\"");
            self.pen(path, stroke);
            self.opacity_and_transform(alpha, transform);
            self.out.push_str("/>");
            return;
        };
        if !written.figures.is_empty() {
            let data = path_data(&written.figures, None);
            let _ = write!(self.out, "<Path Data=\"{data}\" Stroke=\"{fill}\"");
            self.pen(&written.figures, stroke);
            self.opacity_and_transform(alpha, transform);
            self.out.push_str("/>");
        }
        // §8.5.3.2's circles are the stroke's own marks, painted after the rest as the
        // oracle paints them.
        if !written.dots.is_empty() {
            let data = path_data(&written.dots, Some(FillRule::NonZero));
            let _ = write!(self.out, "<Path Data=\"{data}\" Fill=\"{fill}\"");
            self.opacity_and_transform(alpha, transform);
            self.out.push_str("/>");
            self.elements = self.elements.saturating_add(1);
        }
    }

    /// A solid command's colour as markup: section 15.2's `ContextColor` under the document's own
    /// profile where [`super::native`] finds it qualifies and the command is not the glyph of a
    /// run (`in_run`; ADR 4725) where the job did not ask for runs in it too
    /// ([`Options::context_colour_in_runs`]), else the oracle's sRGB. Beside it, what the job's
    /// report counts once the colour is written ([`PageWriter::note_colour`]).
    fn paint_text(
        &mut self,
        command: &Command,
        in_run: bool,
    ) -> (String, Option<Result<usize, ColourAsSrgb>>) {
        let srgb = match command {
            Command::Fill {
                paint: Paint::Solid(color),
                ..
            }
            | Command::Stroke {
                paint: Paint::Solid(color),
                ..
            } => colour(*color).0,
            _ => String::new(),
        };
        if self.profile_parts.is_none() {
            return (srgb, None);
        }
        let Some(found) = self.colours.of(command) else {
            return (srgb, None);
        };
        let page_name = self.part_name();
        let Some(parts) = self.profile_parts.as_deref_mut() else {
            return (srgb, None);
        };
        let verdict = found.and_then(|mark| {
            if self.composed > 0 {
                return Err(ColourAsSrgb::Composed);
            }
            if in_run && !self.context_colour_in_runs {
                return Err(ColourAsSrgb::GlyphRun);
            }
            let part = parts.part_of(mark)?;
            Ok((part, mark))
        });
        match verdict {
            Ok((part, mark)) => {
                let Some(name) = parts.name(part) else {
                    return (srgb, None);
                };
                if mark.output_intent {
                    self.device_profiles.insert(part);
                }
                let reference = names::reference(&page_name, name);
                (
                    native::context_colour(&reference, &mark.components),
                    Some(Ok(part)),
                )
            }
            Err(reason) => (srgb, Some(Err(reason))),
        }
    }

    /// How a glyph fill `command` is stated as the fill of a run: a solid colour as
    /// [`PageWriter::paint_text`] writes it, with what the report counts of it, and the run's
    /// `Opacity`; a shading as no fill at all, the glyph painted by the `<Path>` the classification
    /// admitted it as, with its brush (ADR 4877). `None` for any other paint, and the glyph stays a
    /// path.
    fn run_fill(&mut self, command: &Command) -> Option<(RunFill, f32, Decided)> {
        let Command::Fill { paint, .. } = command else {
            return None;
        };
        match paint {
            Paint::Solid(color) => {
                let (fill, decided) = self.paint_text(command, true);
                Some((RunFill::Colour(fill), color.a, decided))
            }
            // Windows' XPS print path printed a run's text and none of its gradient brush (CI run
            // 47771875350), while the path the same brush fills prints; a run with no `Fill` has
            // "no visible effect" (section 12.1) and keeps the text for search and selection.
            Paint::Shading(_) => Some((RunFill::Unpainted, 1.0, None)),
            _ => None,
        }
    }

    /// Counts a written colour [`PageWriter::paint_text`] decided.
    fn note_colour(&mut self, decided: Option<Result<usize, ColourAsSrgb>>) {
        match decided {
            Some(Ok(part)) => {
                self.native = self.native.saturating_add(1);
                self.profiles.insert(part);
            }
            Some(Err(reason)) => self.as_srgb.push(reason),
            None => {}
        }
    }

    fn opacity_and_transform(&mut self, alpha: f32, transform: Transform) {
        if alpha < 1.0 {
            let _ = write!(self.out, " Opacity=\"{alpha}\"");
        }
        if transform != Transform::IDENTITY {
            let _ = write!(self.out, " RenderTransform=\"{}\"", matrix(transform));
        }
    }

    /// ECMA-388 section 18.6's pen from §8.4.3's line parameters (ADR 4423).
    fn pen(&mut self, path: &Path, stroke: &Stroke) {
        let cap = match stroke.cap {
            LineCap::Butt => "Flat",
            LineCap::Round => "Round",
            LineCap::Square => "Square",
        };
        let join = match (stroke.join, classify::mitre(path, stroke)) {
            (LineJoin::Miter, Mitre::Bevelled) | (LineJoin::Bevel, _) => "Bevel",
            (LineJoin::Miter, _) => "Miter",
            (LineJoin::Round, _) => "Round",
        };
        let _ = write!(
            self.out,
            " StrokeThickness=\"{}\" StrokeStartLineCap=\"{cap}\" StrokeEndLineCap=\"{cap}\" \
             StrokeDashCap=\"{cap}\" StrokeLineJoin=\"{join}\"",
            stroke.width
        );
        if join == "Miter" {
            let _ = write!(
                self.out,
                " StrokeMiterLimit=\"{}\"",
                stroke.miter_limit.max(1.0)
            );
        }
        if !stroke.dash_array.is_empty() {
            // Section 18.6.4 states dashes in multiples of the thickness, §8.4.3.6 in user-space
            // units: each is divided by the width, in `f64` so that the reader's product returns
            // the list's `f32`. `pdf-model` hands over an even array, an odd one already stated
            // twice (§8.4.3.6's cycle); an odd one from elsewhere is doubled the same way.
            let width = f64::from(stroke.width);
            let mut lengths: Vec<f32> = stroke.dash_array.clone();
            if lengths.len() % 2 == 1 {
                lengths.extend_from_slice(&stroke.dash_array);
            }
            let dashes: Vec<String> = lengths
                .iter()
                .map(|length| (f64::from(*length) / width).to_string())
                .collect();
            let _ = write!(
                self.out,
                " StrokeDashArray=\"{}\" StrokeDashOffset=\"{}\"",
                dashes.join(" "),
                f64::from(stroke.dash_phase) / width
            );
        }
    }

    /// An image the oracle draws by §10.7.4's pixel centres, as the oracle's own samples at whole
    /// job pixels under the image's square as a clip (ADR 4470).
    ///
    /// §10.7.4 colours each device pixel of an unsmoothed image by the sample its centre maps back
    /// to; those are the samples written, one a pixel, so a consumer at the job's resolution has
    /// nothing left to resample, and the square's edge is the clip's, drawn as any other.
    fn image_by_centres(
        &mut self,
        image: &Image,
        transform: Transform,
        alpha: f32,
    ) -> Result<(), WriteError> {
        let extent = (self.target.width, self.target.height);
        let Some(samples) =
            render_cpu::unsmoothed_on_device(image, transform, self.target.transform, extent)
        else {
            // No inverse, or no pixel reached: the oracle draws nothing of it either.
            return Ok(());
        };
        // The pixels' rectangle in page space: the unit square onto `width × height` pixels from
        // (left, top), its first row at the top, then the job's matrix undone.
        let on_device = Transform::new(
            float(samples.width),
            0.0,
            0.0,
            -float(samples.height),
            float(samples.left),
            float(samples.top.saturating_add(samples.height)),
        );
        let to_page = self
            .target
            .transform
            .invert()
            .ok_or(WriteError::Inconsistent(self.index))?;
        let png = crate::image::encode(samples.width, samples.height, &samples.data)
            .map_err(WriteError::Png)?;
        let _ = write!(
            self.out,
            "<Canvas><Canvas.Clip><PathGeometry FillRule=\"NonZero\" Transform=\"{}\" Figures=\"M0,0 L1,0 L1,1 L0,1 Z\"/></Canvas.Clip>",
            matrix(transform)
        );
        self.elements = self.elements.saturating_add(3);
        let name = self.image_parts.name_for(png, ImagePart::Png);
        self.image_path(
            name,
            (f64::from(samples.width), f64::from(samples.height)),
            on_device.then(to_page),
            alpha,
        );
        self.out.push_str("</Canvas>");
        Ok(())
    }

    /// Counts an image a job that asked for JPEGs passed through wrote as PNG, and why.
    fn png_for(&mut self, reason: ImageAsPng) {
        if self.verdicts.asked() {
            self.as_png.push(reason);
        }
    }

    /// A qualifying codestream as a JPEG part, its `Viewbox` the frame at the resolution section
    /// 9.1.5.1's precedence gives it (ADR 4493).
    fn jpeg_path(&mut self, passed: &Passed, transform: Transform, alpha: f32) {
        let name = self
            .image_parts
            .name_for(passed.codestream.to_vec(), ImagePart::Jpeg);
        self.image_path(name, passed.facts.viewbox(), transform, alpha);
    }

    /// The image part `name` placed over the unit square of `transform`, `viewbox` its extent in
    /// its own coordinate space (section 13.4.1).
    fn image_path(
        &mut self,
        name: String,
        (width, height): (f64, f64),
        transform: Transform,
        alpha: f32,
    ) {
        let reference = names::reference(&self.part_name(), &format!("/{name}"));
        let _ = write!(self.out, "<Path Data=\"M0,0 L1,0 L1,1 L0,1 Z\"");
        self.opacity_and_transform(alpha, transform);
        let _ = write!(
            self.out,
            "><Path.Fill><ImageBrush ImageSource=\"{reference}\" Viewbox=\"0,0,{width},{height}\" \
             ViewboxUnits=\"Absolute\" Viewport=\"0,0,1,1\" ViewportUnits=\"Absolute\" \
             TileMode=\"None\" Transform=\"1,0,0,-1,0,1\"/></Path.Fill></Path>"
        );
        self.elements = self.elements.saturating_add(3);
        if !self.images.contains(&name) {
            self.images.push(name);
        }
    }

    /// The oracle's raster of commands `0..=last` over `pixels`, placed where it stands.
    fn region(
        &mut self,
        last: usize,
        construct: Construct,
        pixels: [u32; 4],
        whole_page: bool,
    ) -> Result<(), WriteError> {
        let [x0, y0, x1, y1] = pixels;
        let width = x1.saturating_sub(x0);
        let height = y1.saturating_sub(y0);
        if width == 0 || height == 0 {
            return Ok(());
        }
        let mut prefix = self.list.clone();
        prefix.split_off_commands(last.saturating_add(1));
        let target = TargetSpec {
            width,
            height,
            transform: self
                .target
                .transform
                .then(Transform::translate(-float(x0), -float(y0))),
        };
        let raster = render_cpu::CpuRasterizer::new()
            .rasterize(&prefix, target)
            .map_err(|error| WriteError::Raster {
                page: self.index,
                reason: error.to_string(),
            })?;
        let png = encode_raster(&raster)?;
        let bytes = png.len();
        let to_list = self
            .target
            .transform
            .invert()
            .ok_or(WriteError::Inconsistent(self.index))?;
        // The unit square onto the device rectangle, its first row at the top (§8.9.4), then back
        // into the list's space.
        let placement =
            Transform::new(float(width), 0.0, 0.0, -float(height), float(x0), float(y1))
                .then(to_list);
        let name = self.image_parts.name_for(png, ImagePart::Png);
        self.image_path(name, (f64::from(width), f64::from(height)), placement, 1.0);
        let rect = Rect::from_corners(
            to_list.apply(Point::new(float(x0), float(y0))),
            to_list.apply(Point::new(float(x1), float(y1))),
        );
        self.fallbacks.push(Fallback {
            page: self.index,
            rect,
            construct,
            whole_page,
            pixels: u64::from(width).saturating_mul(u64::from(height)),
            bytes,
        });
        Ok(())
    }
}

/// A command's device extent; a group's is its elements' union.
/// Each reason in `reasons`, counted.
fn tally<T: Ord + Copy>(reasons: &[T]) -> std::collections::BTreeMap<T, usize> {
    let mut counted = std::collections::BTreeMap::new();
    for reason in reasons {
        let count: &mut usize = counted.entry(*reason).or_default();
        *count = count.saturating_add(1);
    }
    counted
}

/// A pixel count as a coordinate: exact, since a raster's extent is below `MAX_EXTENT`, 2^24.
#[expect(
    clippy::cast_precision_loss,
    reason = "a raster extent is at most 2^24, which f32 holds exactly"
)]
fn float(pixels: u32) -> f32 {
    pixels as f32
}

fn union(a: [u32; 4], b: [u32; 4]) -> [u32; 4] {
    [
        a[0].min(b[0]),
        a[1].min(b[1]),
        a[2].max(b[2]),
        a[3].max(b[3]),
    ]
}

fn area(pixels: [u32; 4]) -> u64 {
    u64::from(pixels[2].saturating_sub(pixels[0]))
        .saturating_mul(u64::from(pixels[3].saturating_sub(pixels[1])))
}

/// A hash of a path's numbers, for finding its repeats.
fn digest(path: &Path) -> u64 {
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    for command in path.commands() {
        std::mem::discriminant(command).hash(&mut hasher);
        let mut point = |p: &Point| {
            p.x.to_bits().hash(&mut hasher);
            p.y.to_bits().hash(&mut hasher);
        };
        match command {
            PathCommand::MoveTo(p) | PathCommand::LineTo(p) => point(p),
            PathCommand::CurveTo(a, b, c) => {
                point(a);
                point(b);
                point(c);
            }
            PathCommand::Close => {}
        }
    }
    hasher.finish()
}

/// The decoded samples as PNG (ADR 4426 point 2), through [`crate::image::encode`].
fn encode(image: &Image) -> Result<Vec<u8>, WriteError> {
    crate::image::encode(image.width, image.height, &image.data).map_err(WriteError::Png)
}

fn encode_raster(raster: &Raster) -> Result<Vec<u8>, WriteError> {
    crate::image::encode(raster.width, raster.height, &raster.data).map_err(WriteError::Png)
}
