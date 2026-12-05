//! One document's silent job: read under the print intent, checked, written as XPS, checked
//! again, and spooled or written to a file (RFC 0017 section 4.3's silent mode, ADR 4526).
//!
//! The order is the argument. Nothing reaches Windows before every check this tree can make has
//! passed or the reader's level has said to print anyway: ADR 4340's check 1 on the print display
//! list, ADR 4337's annotation losses, and check 3's text half on the package as written — each
//! text field's printed characters found again among the package's own glyph runs (ADR 4481). A
//! loss goes through `print_job::job::decide` once for the whole job (ADR 4512).

use std::fmt::Write as _;

use pdf_model::restriction::Operation;
use pdf_render::Rasterizer as _;
use print_job::job::{Decision, Level, Loss, Mode};
use print_windows::settings::{Chosen, choose};
use print_windows::{Duplex, Paper};
use render_cpu::CpuRasterizer;
use viewer_core::{
    Answer, Command, DocumentId, Event, PrintPage, Printing, Query, Rendered, RestrictionLevel,
    RestrictionPolicy, RestrictionScope, Sheet, Viewer,
};

use crate::options::Options;
use crate::status::Status;

/// The resolution fallback regions are drawn at where `--dpi` is absent: RFC 0017 section 2.3's column.
const DPI: f32 = 300.0;

/// The one document this viewer holds.
const DOCUMENT: DocumentId = DocumentId(1);

/// The job's report, a line at a time, and its status.
pub(crate) struct Outcome {
    /// What the report says.
    pub(crate) lines: Vec<String>,
    /// RFC 0017 section 4.2's exit status.
    pub(crate) status: Status,
}

impl Outcome {
    fn new() -> Self {
        Self {
            lines: Vec::new(),
            status: Status::Printed,
        }
    }

    fn say(&mut self, line: impl Into<String>) {
        self.lines.push(line.into());
    }

    fn end(mut self, status: Status, line: impl Into<String>) -> Self {
        self.say(line);
        self.status = status;
        self
    }
}

/// Why a job stopped before it was delivered: its status and the report's last line.
type Stop = (Status, String);

/// Runs the job for `path` under `options`.
pub(crate) fn run(path: &str, options: &Options) -> Outcome {
    let mut outcome = Outcome::new();
    outcome.say(format!("document: {path}"));
    outcome.say(format!("confinement: {}", crate::CONFINEMENT));
    match prepare(path, options, &mut outcome) {
        Ok((ticket, package)) => deliver(path, options, &ticket.markup(), &package, outcome),
        Err((status, line)) => outcome.end(status, line),
    }
}

/// Everything before the package leaves this program: the document read under the print intent,
/// its pages, the package written and checked, and the job's one decision on its losses.
fn prepare(
    path: &str,
    options: &Options,
    outcome: &mut Outcome,
) -> Result<(print_job::ticket::Ticket, Vec<u8>), Stop> {
    let (mut viewer, preferences, page_count) = open(path, options, outcome)?;
    let document_pages: Option<Vec<(usize, usize)>> = (!preferences.print_page_range.is_empty())
        .then(|| {
            preferences
                .print_page_range
                .iter()
                .filter_map(|&(first, last)| {
                    Some((usize::try_from(first).ok()?, usize::try_from(last).ok()?))
                })
                .collect()
        });
    let ranges = choose(options.pages.clone(), document_pages);
    let selected = selected_pages(ranges.value.as_deref(), page_count);
    if selected.is_empty() {
        return Err((
            Status::Usage,
            format!("no page of the document's {page_count} is in the range asked for"),
        ));
    }
    outcome.say(format!(
        "pages: {} of {page_count} ({})",
        selected.len(),
        match ranges.from {
            print_windows::settings::Source::Queue => "every page",
            from => from.word(),
        }
    ));
    let mut pages: Vec<Box<PrintPage>> = Vec::new();
    for &index in &selected {
        match viewer.query(Query::PrintPage(index)) {
            Answer::PrintPage(page) => pages.push(page),
            _ => {
                return Err((
                    Status::Refused,
                    format!("page {} did not print", index.saturating_add(1)),
                ));
            }
        }
    }
    for page in &pages {
        for report in &page.reports {
            outcome.say(format!("page {}: {report}", page.page.saturating_add(1)));
        }
    }
    let ticket = ticket(options, &preferences, outcome);
    let (package, written_losses) = package(&pages, ticket, options, outcome)?;
    let mut losses = losses_of(&pages);
    losses.extend(written_losses);
    decide(losses, options.level, outcome)?;
    viewer
        .handle(Command::Print(Printing::Finish))
        .for_each(drop);
    Ok((ticket, package))
}

/// The viewer with the document open and a print job started, Table 147, and the page count.
fn open(
    path: &str,
    options: &Options,
    outcome: &mut Outcome,
) -> Result<
    (
        Viewer,
        pdf_model::viewer_preferences::ViewerPreferences,
        usize,
    ),
    Stop,
> {
    let bytes = std::fs::read(path).map_err(|error| {
        (
            Status::Unopened,
            format!("the file cannot be read: {error}"),
        )
    })?;
    let mut viewer = Viewer::new(800, 800, 1.0);
    if let Some(level) = options.level {
        // Table 22's bits 3 and 12 at the reader's level (RFC 0017 section 4.2's `--restrictions`).
        let level = restriction_level(level);
        let policy = RestrictionPolicy::default()
            .with(Operation::Print, level)
            .with(Operation::PrintFaithfully, level);
        let events: Vec<Event> = viewer
            .handle(Command::Restrict(RestrictionScope::Window(policy)))
            .collect();
        settle(&mut viewer, events);
    }
    let events: Vec<Event> = viewer
        .handle(Command::Open {
            id: DOCUMENT,
            bytes: bytes.into(),
            password: None,
            fragment: None,
        })
        .collect();
    if let Some(refused) = unopened(&events) {
        return Err((Status::Unopened, refused));
    }
    settle(&mut viewer, events);
    let preferences = match viewer.query(Query::Preferences) {
        Answer::Preferences(preferences) => preferences,
        _ => pdf_model::viewer_preferences::ViewerPreferences::default(),
    };
    let dpi = options.dpi.unwrap_or(DPI);
    let events: Vec<Event> = viewer
        .handle(Command::Print(Printing::Start(Sheet {
            media: None,
            scale: dpi / 72.0,
            page_scale: 1.0,
        })))
        .collect();
    let Some(page_count) = started(&events, outcome) else {
        return Err((
            Status::Restricted,
            "refused: the document's restrictions on printing, at the reader's level".to_owned(),
        ));
    };
    settle(&mut viewer, events);
    Ok((viewer, preferences, page_count))
}

/// The package written, each fallback said, and the losses check 3's text half finds in it.
fn package(
    pages: &[Box<PrintPage>],
    ticket: print_job::ticket::Ticket,
    options: &Options,
    outcome: &mut Outcome,
) -> Result<(Vec<u8>, Vec<Loss>), Stop> {
    let to_write: Vec<print_job::xps::PageToWrite<'_>> = pages
        .iter()
        .map(|page| {
            Some(print_job::xps::PageToWrite {
                list: &page.list,
                target: page.target?,
                glyphs: &page.glyphs,
                images: &page.images,
            })
        })
        .collect::<Option<Vec<_>>>()
        .ok_or_else(|| {
            (
                Status::Refused,
                "a page is past the size a page may be drawn at this resolution".to_owned(),
            )
        })?;
    let written = print_job::xps::write(
        &to_write,
        &ticket,
        &print_job::xps::Options {
            jpeg_passthrough: options.jpeg_passthrough,
        },
    )
    .map_err(|error| {
        (
            Status::Refused,
            format!("the package was not written: {error}"),
        )
    })?;
    for fallback in &written.fallbacks {
        outcome.say(format!(
            "fallback: page {}, {} at {:?}, {} px, {} bytes, {}",
            fallback.page.saturating_add(1),
            if fallback.whole_page {
                "the page"
            } else {
                "a region"
            },
            fallback.rect,
            fallback.pixels,
            fallback.bytes,
            fallback.construct.row(),
        ));
    }
    let lost = text_lost(&written.package, pages).map_err(|error| {
        (
            Status::Refused,
            format!("the package written does not read back: {error}"),
        )
    })?;
    outcome.say(format!(
        "package: {} bytes, {} pages, {} fallback regions",
        written.package.len(),
        pages.len(),
        written.fallbacks.len()
    ));
    Ok((written.package, lost))
}

/// ADR 4512's one decision for the job: a silent job never asks.
fn decide(losses: Vec<Loss>, level: Option<Level>, outcome: &mut Outcome) -> Result<(), Stop> {
    match print_job::job::decide(losses, level, Mode::Silent) {
        Decision::Print { said, warned } => {
            for loss in &said {
                outcome.say(format!("printed with a loss: {}", loss.sentence));
            }
            if warned && !said.is_empty() {
                outcome.status = Status::Warned;
            }
            Ok(())
        }
        Decision::Ask(losses) | Decision::Refuse(losses) => {
            for loss in &losses {
                outcome.say(format!("refused: {}", loss.sentence));
            }
            let status = if level == Some(Level::On) {
                Status::Restricted
            } else {
                Status::Refused
            };
            Err((
                status,
                "a silent job refuses a page that would print without a mark; \
                 --restrictions=warn prints it and says each"
                    .to_owned(),
            ))
        }
    }
}

/// The package to the file `--dry-run` names, or to the queue.
fn deliver(
    path: &str,
    options: &Options,
    ticket: &str,
    package: &[u8],
    mut outcome: Outcome,
) -> Outcome {
    if let Some(out) = &options.dry_run {
        return match std::fs::write(out, package) {
            Ok(()) => {
                outcome.say(format!("dry run: the package is written to {out}"));
                outcome
            }
            Err(error) => outcome.end(
                Status::Unsent,
                format!("dry run: {out} could not be written: {error}"),
            ),
        };
    }
    let printer = match print_windows::printers().and_then(|known| {
        let default = if options.printer.is_none() {
            print_windows::default_printer()?
        } else {
            None
        };
        print_windows::choose_printer(options.printer.as_deref(), &known, default)
    }) {
        Ok(printer) => printer,
        Err(error) => return outcome.end(Status::Unsent, format!("not spooled: {error}")),
    };
    outcome.say(format!(
        "printer: {printer} ({})",
        if options.printer.is_some() {
            "named"
        } else {
            "the default"
        }
    ));
    match print_windows::queue_defaults(&printer) {
        Ok(queue) => outcome.say(format!(
            "the queue's DEVMODE: copies {:?}, duplex {:?}, paper {:?}; XPS driver {}",
            queue.copies,
            queue.duplex,
            queue.paper,
            match queue.xps_driver {
                Some(true) => "yes",
                Some(false) => "no",
                None => "unknown",
            }
        )),
        Err(error) => outcome.say(format!("the queue's DEVMODE was not read: {error}")),
    }
    let name = std::path::Path::new(path).file_name().map_or_else(
        || path.to_owned(),
        |name| name.to_string_lossy().into_owned(),
    );
    match print_windows::spool(&print_windows::Job {
        printer: &printer,
        name: &name,
        ticket,
        package,
    }) {
        Ok(spooled) => {
            outcome.say(format!(
                "spooled: {} pages as {:?} to {printer}",
                spooled.pages, spooled.target
            ));
            outcome
        }
        Err(error) => outcome.end(Status::Unsent, format!("not spooled: {error}")),
    }
}

/// The job's ticket, each setting from RFC 0017 section 4.3's three sources, each said in the report.
fn ticket(
    options: &Options,
    preferences: &pdf_model::viewer_preferences::ViewerPreferences,
    outcome: &mut Outcome,
) -> print_job::ticket::Ticket {
    // Table 147's `/NumCopies` is an integer with no stated range; a count below one states no
    // copies to print, so it is not taken.
    let document_copies = preferences
        .num_copies
        .and_then(|copies| u32::try_from(copies).ok())
        .filter(|copies| *copies > 0);
    let document_duplex = preferences.duplex.map(|duplex| match duplex {
        pdf_model::viewer_preferences::Duplex::Simplex => Duplex::Simplex,
        pdf_model::viewer_preferences::Duplex::FlipShortEdge => Duplex::FlipShortEdge,
        pdf_model::viewer_preferences::Duplex::FlipLongEdge => Duplex::FlipLongEdge,
    });
    let copies = choose(options.copies, document_copies);
    let duplex = choose(options.duplex, document_duplex);
    let paper: Chosen<Paper> = choose(options.paper, None);
    outcome.say(setting("copies", copies));
    outcome.say(setting("duplex", duplex));
    outcome.say(setting("paper", paper));
    print_job::ticket::Ticket {
        copies: copies.value,
        duplex: duplex.value,
        paper: paper.value,
    }
}

/// One setting's report line.
fn setting<T: std::fmt::Debug>(name: &str, chosen: Chosen<T>) -> String {
    let mut line = format!("{name}: ");
    match chosen.value {
        Some(value) => {
            let _ = write!(line, "{value:?} ({})", chosen.from.word());
        }
        None => line.push_str(chosen.from.word()),
    }
    line
}

/// The zero-based pages `ranges` (one-based, inclusive) select of `count`, in order and once
/// each; every page where no range is stated.
pub(crate) fn selected_pages(ranges: Option<&[(usize, usize)]>, count: usize) -> Vec<usize> {
    let Some(ranges) = ranges else {
        return (0..count).collect();
    };
    let mut pages: Vec<usize> = ranges
        .iter()
        .flat_map(|&(first, last)| first.saturating_sub(1)..last.min(count))
        .collect();
    pages.sort_unstable();
    pages.dedup();
    pages
}

/// Each page's losses (ADR 4512 point 1), with its page.
fn losses_of(pages: &[Box<PrintPage>]) -> Vec<Loss> {
    pages
        .iter()
        .flat_map(|page| {
            page.losses().into_iter().map(|sentence| Loss {
                page: page.page,
                sentence,
            })
        })
        .collect()
}

/// Check 3's text half before anything is sent (ADR 4481): the package read back, and each text
/// field's printed characters looked for among its own page's glyph runs inside the widget.
fn text_lost(package: &[u8], pages: &[Box<PrintPage>]) -> Result<Vec<Loss>, String> {
    let read = print_job::xps::read_pages(package, &print_job::xps::Limits::default())
        .map_err(|error| error.to_string())?;
    let mut losses = Vec::new();
    for (page, back) in pages.iter().zip(&read) {
        let texts: Vec<print_job::check::FieldText<'_>> = page
            .fields
            .iter()
            .filter(|field| field.is_text)
            .map(|field| print_job::check::FieldText {
                name: &field.field,
                printed: &field.printed,
                area: field.area,
            })
            .collect();
        for lost in print_job::check::text_kept(&back.glyphs, &texts) {
            losses.push(Loss {
                page: page.page,
                sentence: format!(
                    "page {}: field {:?} printed {:?}, and the package's glyph runs there read {:?}",
                    page.page.saturating_add(1),
                    lost.field,
                    lost.printed,
                    lost.read
                ),
            });
        }
    }
    Ok(losses)
}

/// The sentence an open that did not succeed is reported with, if it did not.
fn unopened(events: &[Event]) -> Option<String> {
    events.iter().find_map(|event| match event {
        Event::OpenFailed { reason, .. } => Some(format!("the document does not open: {reason}")),
        Event::PasswordRequired { .. } => Some(
            "the document needs a password, and --password-stdin is RFC 0017's phase 3".to_owned(),
        ),
        _ => None,
    })
}

/// The page count of a print job the viewer started, saying a warned restriction; `None` where
/// the document's restrictions refused it or asked, which a silent job cannot answer.
fn started(events: &[Event], outcome: &mut Outcome) -> Option<usize> {
    let mut pages = None;
    for event in events {
        match event {
            Event::Printing { pages: count, .. } => pages = Some(*count),
            Event::Warned { notes, .. } => {
                for note in notes {
                    outcome.say(format!("restriction, printed at warn: {note}"));
                }
            }
            Event::Refused { notes, .. } | Event::Asking { notes, .. } => {
                for note in notes {
                    outcome.say(format!("restriction: {note}"));
                }
                return None;
            }
            _ => {}
        }
    }
    pages
}

/// `--restrictions`' level as the viewer's (`CLAUDE.md`'s four).
fn restriction_level(level: Level) -> RestrictionLevel {
    match level {
        Level::Off => RestrictionLevel::Off,
        Level::Warn => RestrictionLevel::Warn,
        Level::Ask => RestrictionLevel::Ask,
        Level::On => RestrictionLevel::On,
    }
}

/// Answers whatever renders the events asked for, so that the viewer holds a frame.
fn settle(viewer: &mut Viewer, events: Vec<Event>) {
    for event in events {
        let Event::NeedsRender(request) = event else {
            continue;
        };
        // A page the processor cannot draw leaves the viewer without that frame, which the print
        // interpretation does not need: it is asked for by `Query::PrintPage`, not drawn here.
        let Ok(raster) = CpuRasterizer::new().rasterize(&request.list, request.target) else {
            continue;
        };
        let more: Vec<Event> = viewer
            .handle(Command::RenderReady {
                token: request.token,
                rendered: Rendered::Raster(raster),
            })
            .collect();
        settle(viewer, more);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ranges_select_each_page_once_and_in_order_within_the_document() {
        assert_eq!(selected_pages(None, 3), vec![0, 1, 2]);
        assert_eq!(
            selected_pages(Some(&[(7, 7), (1, 3), (2, 2)]), 10),
            vec![0, 1, 2, 6]
        );
        assert_eq!(selected_pages(Some(&[(2, 9)]), 3), vec![1, 2]);
        assert_eq!(selected_pages(Some(&[(5, 6)]), 3), Vec::<usize>::new());
    }
}
