//! This tree's corpus gate, run over documents that are not the corpus.
//!
//! # Why this is a copy of `crates/pdf-model/tests/corpus.rs` rather than a call into it
//!
//! That file is a *gate*: its counts are a ratchet with a constant per category, and every
//! one of those constants is an argument about the 974 pdf.js documents. Pointing it at a new
//! population would move every constant at once and the numbers would then be about nothing.
//! `doc/todo/03` says this outright — a new corpus is a separate command until it has earned
//! a place — so what is shared is the *shape* of the report and not the ratchet.
//!
//! What the shape is, and it is the gate's own five questions: does the document open, does
//! it reach a first page, does it draw with nothing reported, what does it report, and does
//! it take longer than the per-document budget.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use pdf_render::{Rasterizer as _, TargetSpec};
use pdf_syntax::{Document, SyntaxError};
use render_cpu::{CpuRasterError, CpuRasterizer};

/// Pixel budget per page, the same one `tests/corpus.rs` uses.
const PIXEL_BUDGET: u64 = 64 << 20;

/// What `tests/corpus.rs` allows one document, and what a report here means by "slow".
pub const PER_DOCUMENT_BUDGET: Duration = Duration::from_secs(30);

/// What happened to one document.
#[derive(Debug, Clone)]
pub enum Outcome {
    /// Opened, reached a first page, and drew with nothing reported.
    Complete,
    /// Drew, and said what it could not draw.
    Incomplete(String),
    /// §7.6.4.1's default user password was refused; a person would be asked for one.
    Locked,
    /// Encrypted in a way §7.6 states and this reader does not implement.
    UnreadableEncryption(String),
    /// Could not be opened at all.
    Unopenable(String),
    /// Opened, and has no reachable first page.
    Pageless,
    /// Could not be read off the disk.
    Unreadable(String),
}

/// One document's line in the report.
#[derive(Debug, Clone)]
pub struct Verdict {
    /// The document's file name.
    pub name: String,
    /// What happened.
    pub outcome: Outcome,
    /// How long it took to open, interpret and rasterise.
    pub taken: Duration,
    /// Codes shown on page one that reached no glyph while the page reported nothing.
    pub codes_without_a_glyph: usize,
    /// Codes shown on page one that reached a glyph the font program describes as empty,
    /// while the page reported nothing.
    ///
    /// Separate from the count above, because only one of the two is a mark the reader loses.
    /// ADR 0270.
    pub codes_reaching_a_blank_glyph: usize,
    /// Pixels the first page's draw composited ([`CpuRasterizer::composited`]): the measure the
    /// backend's bound on one draw counts, which `composited` censuses.
    pub composited: u64,
    /// How long the first page's draw took, apart from opening and interpreting it.
    pub drawn: Duration,
    /// The backend's refusal of the draw for passing one of its bounds — on composited pixels, once
    /// spent or demanded by the list before it is drawn, or on one path's edges — said rather than
    /// dropped with the other rasteriser errors: a page refused here shows the reader nothing.
    pub refused: Option<String>,
    /// The commands page one's display list holds, beside [`Verdict::composited`]: a page that
    /// opened and drew no pixel is told apart by them from a page whose list was empty, the
    /// two shapes of a page that shows the reader nothing.
    pub commands: usize,
    /// Whether page one reached the rasteriser and the draw returned without an error.
    pub drew: bool,
}

impl Verdict {
    /// Whether the document drew with nothing reported.
    #[must_use]
    pub const fn is_complete(&self) -> bool {
        matches!(self.outcome, Outcome::Complete)
    }

    /// Whether page one was drawn and no pixel of it was composited: the document opened and
    /// the reader is shown an empty page.
    #[must_use]
    pub const fn drew_nothing(&self) -> bool {
        self.drew && self.composited == 0
    }

    /// Whether it took longer than [`PER_DOCUMENT_BUDGET`].
    #[must_use]
    pub fn is_slow(&self) -> bool {
        self.taken > PER_DOCUMENT_BUDGET
    }
}

/// Runs every document in `files` and returns one verdict apiece, in the input's order.
///
/// Rasterisation is included for the reason `tests/corpus.rs` gives: it is where a display
/// list with impossible geometry would surface, and the interpreter is capable of making one.
#[must_use]
pub fn survey(files: &[PathBuf]) -> Vec<Verdict> {
    // Each document on a thread of its own rather than as an item of the pool's `par_iter`: a pool
    // thread waiting on a document's nested work would run the next document on top of it, and the
    // interpreter's depth bound counts one per stack (review 2317's C01, ADR 3941).
    pdf_model::own_threads::map(
        files,
        rayon::current_num_threads(),
        || (),
        |(), _, path| examine(path, 1.0),
    )
    .unwrap_or_else(|error| {
        eprintln!("safedocs: no thread could be started ({error}); surveying on this one");
        files.iter().map(|path| examine(path, 1.0)).collect()
    })
}

/// Opens, interprets and rasterises one document's first page at `scale`.
fn examine(path: &Path, scale: f32) -> Verdict {
    let name = path.file_name().map_or_else(
        || path.display().to_string(),
        |name| name.to_string_lossy().into_owned(),
    );
    let started = Instant::now();
    let mut noted = Noted::default();
    let outcome = read_and_draw(path, scale, &mut noted);
    Verdict {
        name,
        outcome,
        taken: started.elapsed(),
        codes_without_a_glyph: noted.without_a_glyph,
        codes_reaching_a_blank_glyph: noted.blank,
        composited: noted.composited,
        drawn: noted.drawn,
        refused: noted.refused,
        commands: noted.commands,
        drew: noted.drew,
    }
}

/// Opens, interprets and rasterises each document's first page at `scale` **one at a time**, so
/// that each draw's time is its own and not a share of a loaded pool: the census `render_cpu`'s
/// bound on composited pixels is sized from (`composited`). The bound is sized at 1:1; a smaller
/// scale is for a page that cannot finish there.
#[must_use]
pub fn census(files: &[PathBuf], scale: f32) -> Vec<Verdict> {
    files.iter().map(|path| examine(path, scale)).collect()
}

/// What one document's page one said that its [`Outcome`] does not carry.
#[derive(Debug, Default)]
struct Noted {
    /// Codes that reached no glyph at all.
    without_a_glyph: usize,
    /// Codes that reached a glyph the program describes as empty.
    blank: usize,
    /// [`Verdict::composited`].
    composited: u64,
    /// [`Verdict::drawn`].
    drawn: Duration,
    /// [`Verdict::refused`].
    refused: Option<String>,
    /// [`Verdict::commands`].
    commands: usize,
    /// [`Verdict::drew`].
    drew: bool,
}

/// The body of [`examine`], separated so that the timing wraps every path out of it.
fn read_and_draw(path: &Path, scale: f32, noted: &mut Noted) -> Outcome {
    // On disk rather than whole, as the viewer opens it (ADR 0809): what a document costs to
    // survey is then what page one reads, and a six-gigabyte file is measured by its page.
    let bytes = match pdf_syntax::FileBytes::on_disk(path) {
        Ok(bytes) => bytes,
        Err(error) => return Outcome::Unreadable(error.to_string()),
    };
    let document = match Document::open(bytes) {
        Ok(document) => document,
        Err(SyntaxError::PasswordRequired) => return Outcome::Locked,
        Err(error @ SyntaxError::UnsupportedEncryption { .. }) => {
            return Outcome::UnreadableEncryption(error.to_string());
        }
        Err(error) => return Outcome::Unopenable(error.to_string()),
    };
    let Some(page) = pdf_model::Pages::new(&document).get(0) else {
        return Outcome::Pageless;
    };

    let interpretation = pdf_model::interpret(&document, &page);
    noted.commands = interpretation.display_list.commands().len();
    if interpretation.is_complete() {
        noted.without_a_glyph = interpretation.codes_without_a_glyph;
        noted.blank = interpretation.codes_reaching_a_blank_glyph;
    }
    if let Ok(target) = TargetSpec::for_page(&interpretation.display_list, scale, PIXEL_BUDGET) {
        // Every other error is discarded deliberately: an unsupported command is already counted
        // below. What this call proves is that the rasteriser returns rather than panicking or
        // looping — and the one refusal that leaves the page blank is kept, to be said.
        let mut rasterizer = CpuRasterizer::new();
        let drawing = Instant::now();
        let drawn = rasterizer.rasterize(&interpretation.display_list, target);
        noted.drawn = drawing.elapsed();
        noted.composited = rasterizer.composited();
        noted.drew = drawn.is_ok();
        if let Err(
            refusal @ (CpuRasterError::CompositedArea { .. }
            | CpuRasterError::CompositedDemand { .. }
            | CpuRasterError::PathEdges { .. }),
        ) = drawn
        {
            noted.refused = Some(refusal.to_string());
        }
    }
    if interpretation.is_complete() {
        Outcome::Complete
    } else {
        Outcome::Incomplete(format!("{:?}", interpretation.unsupported))
    }
}

/// Whether the sandboxed image decoder is available, and why not when it is not.
///
/// `tests/corpus.rs` *fails* on this, because a missing worker would silently turn 152
/// documents' images into reports and move its ratchets. Nothing here is ratcheted, so this
/// reports instead — but it still has to be said, for the same reason: a survey run without
/// the worker is a different measurement wearing the same words.
///
/// # Errors
///
/// The confinement's own sentence, when the worker cannot be started or confined.
pub fn sandbox_available() -> Result<(), String> {
    pdf_sandbox::Sandbox::shared()
        .confinement()
        .map(drop)
        .map_err(|error| error.to_string())
}
