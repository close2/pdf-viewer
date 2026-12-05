//! One document's job: read under the print intent, checked, written as XPS, checked again, and
//! spooled or written to a file — silently (RFC 0017 section 4.3, ADR 4526), or after the system's
//! print dialog under `--choose` (ADR 4541), and followed in the queue under `--wait` (ADR 4543).
//!
//! The order is the argument. Nothing reaches Windows before every check this tree can make has
//! passed or the reader's level has said to print anyway: ADR 4340's check 1 on the print display
//! list, ADR 4337's annotation losses, and check 3's text half on the package as written — each
//! text field's printed characters found again among the package's own glyph runs (ADR 4481). A
//! loss goes through `print_job::job::decide` once for the whole job (ADR 4512).

use pdf_model::restriction::Operation;
use pdf_render::Rasterizer as _;
use print_job::job::{Decision, Level, Loss, Mode};
use print_windows::devmode::{Devmode, PaperSize, Seed, fallback_dpi};
use print_windows::dialog::{Answer as DialogAnswer, chosen_ranges, offered_ranges};
use print_windows::settings::{Chosen, Source, answered, choose};
use print_windows::wait::Ended;
use print_windows::{Duplex, JobTicket};
use render_cpu::CpuRasterizer;
use viewer_core::{
    Answer, Command, DocumentId, Event, PrintPage, Printing, Query, Rendered, RestrictionLevel,
    RestrictionPolicy, RestrictionScope, Secret, Sheet, Viewer,
};

use crate::options::Options;
use crate::status::Status;

/// The resolution fallback regions are drawn at where neither `--dpi` nor the printer states one:
/// RFC 0017 section 2.3's column.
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

/// Runs the job for `path` under `options`, with `password` from standard input where
/// `--password-stdin` asked for one.
pub(crate) fn run(path: &str, options: &Options, password: Option<&Secret>) -> Outcome {
    let mut outcome = Outcome::new();
    outcome.say(format!("document: {path}"));
    outcome.say(format!("confinement: {}", crate::CONFINEMENT));
    match prepare(path, options, password, &mut outcome) {
        Ok(ready) => deliver(path, options, &ready, outcome),
        Err((status, line)) => outcome.end(status, line),
    }
}

/// The queue a job goes to, and what it states.
struct Destination {
    /// Its name, as `EnumPrinters` lists it.
    printer: String,
    /// Its `DEVMODE` and resolutions, where they could be read.
    queue: Option<print_windows::QueueDefaults>,
}

/// What [`prepare`] hands to [`deliver`].
struct Ready {
    /// The package.
    package: Vec<u8>,
    /// The ticket this tree wrote, which a silent job is spooled under.
    ticket: print_job::ticket::Ticket,
    /// The dialog's whole `DEVMODE`, which a `--choose` job is spooled under instead (ADR 4541).
    devmode: Option<Vec<u8>>,
    /// The queue; `None` under `--dry-run`.
    printer: Option<String>,
}

/// What the job's settings are, from wherever each came.
struct Plan {
    /// The one-based ranges, and where they came from.
    ranges: Chosen<Vec<(usize, usize)>>,
    /// Copies.
    copies: Chosen<u32>,
    /// Sides.
    duplex: Chosen<Duplex>,
    /// Paper; a dialog's paper this tree has no name for is reported by its number and left to the
    /// `DEVMODE`.
    paper: Chosen<PaperSize>,
    /// Collation, which only a dialog states.
    collate: Chosen<bool>,
    /// The dialog's `DEVMODE`, under `--choose`.
    devmode: Option<Vec<u8>>,
    /// The resolution fallback regions are drawn at, and where it came from.
    dpi: (f32, &'static str),
    /// The queue.
    printer: Option<String>,
}

/// Everything before the package leaves this program: the queue and what it states, the document,
/// the dialog under `--choose`, the pages, the package written and checked, and the job's one
/// decision on its losses.
fn prepare(
    path: &str,
    options: &Options,
    password: Option<&Secret>,
    outcome: &mut Outcome,
) -> Result<Ready, Stop> {
    // The document first: a file that does not open is status 3 whatever the queues hold.
    let (mut viewer, preferences, page_count) = open(path, options, password)?;
    let destination = destination(options, outcome)?;
    let plan = match &destination {
        Some(destination) if options.choose => {
            ask_the_dialog(options, &preferences, page_count, destination, outcome)?
        }
        _ => silent_plan(options, &preferences, destination.as_ref(), outcome),
    };
    let selected = selected_pages(plan.ranges.value.as_deref(), page_count);
    if selected.is_empty() {
        return Err((
            Status::Usage,
            format!("no page of the document's {page_count} is in the range asked for"),
        ));
    }
    outcome.say(format!(
        "pages: {} of {page_count} ({})",
        selected.len(),
        match plan.ranges.from {
            Source::Queue => "every page",
            from => from.word(),
        }
    ));
    for line in [
        setting("copies", worded(&plan.copies), plan.copies.from),
        setting("collate", worded(&plan.collate), plan.collate.from),
        setting("duplex", worded(&plan.duplex), plan.duplex.from),
        setting(
            "paper",
            plan.paper.value.map(|paper| paper.to_string()),
            plan.paper.from,
        ),
    ] {
        outcome.say(line);
    }
    outcome.say(format!("resolution: {} dpi ({})", plan.dpi.0, plan.dpi.1));
    let mode = if plan.devmode.is_some() {
        Mode::Dialog
    } else {
        Mode::Silent
    };
    let Started {
        pages: page_count_started,
        asked,
    } = start(&mut viewer, plan.dpi.0, mode, outcome)?;
    if page_count_started != page_count {
        return Err((
            Status::Refused,
            format!(
                "the print job counts {page_count_started} pages where the document counted \
                 {page_count}"
            ),
        ));
    }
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
    let ticket = print_job::ticket::Ticket {
        copies: plan.copies.value,
        duplex: plan.duplex.value,
        paper: match plan.paper.value {
            Some(PaperSize::Named(paper)) => Some(paper),
            _ => None,
        },
    };
    let (package, written_losses) = package(&pages, ticket, options, outcome)?;
    let mut losses = losses_of(&pages);
    losses.extend(written_losses);
    decide(losses, &asked, options.level, mode, outcome)?;
    viewer
        .handle(Command::Print(Printing::Finish))
        .for_each(drop);
    Ok(Ready {
        package,
        ticket,
        devmode: plan.devmode,
        printer: plan.printer,
    })
}

/// The queue, named or the default, and what its `DEVMODE` states; `None` under `--dry-run`, which
/// sends nothing. Under `--choose` it is where the dialog opens.
fn destination(options: &Options, outcome: &mut Outcome) -> Result<Option<Destination>, Stop> {
    if options.dry_run.is_some() {
        return Ok(None);
    }
    let printer = print_windows::printers()
        .and_then(|known| {
            let default = if options.printer.is_none() {
                print_windows::default_printer()?
            } else {
                None
            };
            print_windows::choose_printer(options.printer.as_deref(), &known, default)
        })
        .map_err(|error| (Status::Unsent, format!("not spooled: {error}")))?;
    outcome.say(format!(
        "printer: {printer} ({})",
        if options.printer.is_some() {
            "named"
        } else {
            "the default"
        }
    ));
    let queue = match print_windows::queue_defaults(&printer) {
        Ok(queue) => {
            outcome.say(queue_line(
                "the queue's DEVMODE",
                queue.devmode,
                queue.xps_driver,
            ));
            Some(queue)
        }
        Err(error) => {
            outcome.say(format!("the queue's DEVMODE was not read: {error}"));
            None
        }
    };
    Ok(Some(Destination { printer, queue }))
}

/// A `DEVMODE`'s report line.
fn queue_line(what: &str, devmode: Devmode, xps_driver: Option<bool>) -> String {
    let stated = devmode.settings();
    format!(
        "{what}: copies {:?}, collate {:?}, duplex {:?}, paper {:?}, resolution {:?}; XPS driver {}",
        stated.copies,
        stated.collate,
        stated.duplex,
        stated.paper,
        devmode.resolution(),
        match xps_driver {
            Some(true) => "yes",
            Some(false) => "no",
            None => "unknown",
        }
    )
}

/// The viewer with the document open, Table 147, and the page count.
fn open(
    path: &str,
    options: &Options,
    password: Option<&Secret>,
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
    // A copy for this document: a `Secret` is not `Clone`, and each open takes its own (ADR 4544).
    let password = password.map(|password| {
        let mut copy = Secret::new();
        copy.push_str(password.reveal());
        copy
    });
    let supplied = password.is_some();
    let events: Vec<Event> = viewer
        .handle(Command::Open {
            id: DOCUMENT,
            bytes: bytes.into(),
            password,
            fragment: None,
        })
        .collect();
    if let Some(refused) = unopened(&events, supplied) {
        return Err((Status::Unopened, refused));
    }
    settle(&mut viewer, events);
    let preferences = match viewer.query(Query::Preferences) {
        Answer::Preferences(preferences) => preferences,
        _ => pdf_model::viewer_preferences::ViewerPreferences::default(),
    };
    let Answer::Count(page_count) = viewer.query(Query::PageCount) else {
        return Err((
            Status::Unopened,
            "the document opened with no page count".to_owned(),
        ));
    };
    Ok((viewer, preferences, page_count))
}

/// What [`start`] found: the print job's page count, and each Table 22 restriction the viewer
/// asked about under `--choose`, which the job's one question puts after the dialog (ADR 4569).
struct Started {
    /// The pages the print job counts.
    pages: usize,
    /// One sentence per restriction asked, each held for the question.
    asked: Vec<String>,
}

/// The print job started at `dpi`, or the refusal of the document's restrictions.
///
/// Under `--choose` a question the viewer asks (`Event::Asking`, Table 22's bit 3 or bit 12 at
/// `ask`) is answered yes **for the interpretation only**: the pages have to be read for paper
/// before the job knows its losses, and the reader is owed one question naming the restriction and
/// every loss together (ADR 4569). Nothing leaves this program until [`decide`] has put that
/// question and had a yes; a no stops the job with nothing spooled. A silent job has nobody to ask,
/// so a question refuses it, as ADR 4337 point 5 has it.
fn start(
    viewer: &mut Viewer,
    dpi: f32,
    mode: Mode,
    outcome: &mut Outcome,
) -> Result<Started, Stop> {
    let mut events: Vec<Event> = viewer
        .handle(Command::Print(Printing::Start(Sheet {
            media: None,
            scale: dpi / 72.0,
            page_scale: 1.0,
        })))
        .collect();
    let mut asked = Vec::new();
    loop {
        match started(&events, mode, outcome) {
            Reading::Printing(pages) => {
                settle(viewer, events);
                return Ok(Started { pages, asked });
            }
            Reading::Asking(notes) => {
                asked.extend(notes);
                let answered: Vec<Event> = viewer
                    .handle(Command::Answer {
                        document: DOCUMENT,
                        proceed: true,
                    })
                    .collect();
                settle(viewer, events);
                events = answered;
            }
            Reading::Refused => {
                return Err((
                    Status::Restricted,
                    "refused: the document's restrictions on printing, at the reader's level"
                        .to_owned(),
                ));
            }
        }
    }
}

/// What one batch of the viewer's events says about a print job.
enum Reading {
    /// It is printing, with this many pages.
    Printing(usize),
    /// It waits on a question, whose sentences these are.
    Asking(Vec<String>),
    /// A restriction refused it, or asked where nobody can answer, or it did not start.
    Refused,
}

/// The print job's state in `events`, saying each restriction and each warned one.
fn started(events: &[Event], mode: Mode, outcome: &mut Outcome) -> Reading {
    let mut pages = None;
    for event in events {
        match event {
            Event::Printing { pages: count, .. } => pages = Some(*count),
            Event::Warned { notes, .. } => {
                for note in notes {
                    outcome.say(format!("restriction, printed at warn: {note}"));
                }
            }
            Event::Asking { notes, .. } if mode == Mode::Dialog => {
                for note in notes {
                    outcome.say(format!("restriction, asked after the dialog: {note}"));
                }
                return Reading::Asking(notes.clone());
            }
            Event::Refused { notes, .. } | Event::Asking { notes, .. } => {
                for note in notes {
                    outcome.say(format!("restriction: {note}"));
                }
                return Reading::Refused;
            }
            _ => {}
        }
    }
    pages.map_or(Reading::Refused, Reading::Printing)
}

/// What Table 147 asks of a print dialog, as this program's types.
struct Requested {
    /// `/PrintPageRange`, one-based and inclusive.
    ranges: Option<Vec<(usize, usize)>>,
    /// `/NumCopies`, where at least one.
    copies: Option<u32>,
    /// `/Duplex`.
    duplex: Option<Duplex>,
}

/// Table 147's entries as this program's types.
fn table_147(preferences: &pdf_model::viewer_preferences::ViewerPreferences) -> Requested {
    let ranges = (!preferences.print_page_range.is_empty()).then(|| {
        preferences
            .print_page_range
            .iter()
            .filter_map(|&(first, last)| {
                Some((usize::try_from(first).ok()?, usize::try_from(last).ok()?))
            })
            .collect()
    });
    // Table 147's `/NumCopies` is an integer with no stated range; a count below one states no
    // copies to print.
    let copies = preferences
        .num_copies
        .and_then(|copies| u32::try_from(copies).ok())
        .filter(|copies| *copies > 0);
    let duplex = preferences.duplex.map(|duplex| match duplex {
        pdf_model::viewer_preferences::Duplex::Simplex => Duplex::Simplex,
        pdf_model::viewer_preferences::Duplex::FlipShortEdge => Duplex::FlipShortEdge,
        pdf_model::viewer_preferences::Duplex::FlipLongEdge => Duplex::FlipLongEdge,
    });
    Requested {
        ranges,
        copies,
        duplex,
    }
}

/// A silent job's settings, RFC 0017 section 4.3's order: options, else Table 147, else the queue
/// — except `/NumCopies`, which a silent job does not take (ADR 4546).
fn silent_plan(
    options: &Options,
    preferences: &pdf_model::viewer_preferences::ViewerPreferences,
    destination: Option<&Destination>,
    outcome: &mut Outcome,
) -> Plan {
    let document = table_147(preferences);
    if let (None, Some(asked)) = (options.copies, document.copies) {
        outcome.say(format!(
            "the document's /NumCopies asks for {asked}: a silent job prints a document's copy \
             count only where --copies states it, or under --choose, where the dialog offers it \
             (ADR 4546)"
        ));
    }
    let queue = destination.and_then(|destination| destination.queue.as_ref());
    Plan {
        ranges: choose(options.pages.clone(), document.ranges),
        copies: choose(options.copies, None),
        duplex: choose(options.duplex, document.duplex),
        paper: choose(options.paper.map(PaperSize::Named), None),
        collate: choose(None, None),
        devmode: None,
        dpi: resolution(
            options.dpi,
            queue.map(|queue| (queue.devmode, queue.resolutions.as_slice())),
        ),
        printer: destination.map(|destination| destination.printer.clone()),
    }
}

/// Under `--choose`: the dialog opened on the destination, offered the job's settings — options,
/// else Table 147, `/NumCopies` included, since this is the dialog §12.2 names — and its answer
/// taken whole (ADR 4541). A cancelled dialog is RFC 0017 section 4.2's status 8.
fn ask_the_dialog(
    options: &Options,
    preferences: &pdf_model::viewer_preferences::ViewerPreferences,
    page_count: usize,
    destination: &Destination,
    outcome: &mut Outcome,
) -> Result<Plan, Stop> {
    let document = table_147(preferences);
    let ranges = choose(options.pages.clone(), document.ranges);
    let copies = choose(options.copies, document.copies);
    let duplex = choose(options.duplex, document.duplex);
    let paper = choose(options.paper, None);
    for (name, offered) in [
        ("copies", copies.value.map(|copies| copies.to_string())),
        ("duplex", duplex.value.map(|duplex| format!("{duplex:?}"))),
        ("paper", paper.value.map(|paper| format!("{paper:?}"))),
        (
            "pages",
            ranges.value.as_ref().map(|ranges| format!("{ranges:?}")),
        ),
    ] {
        if let Some(offered) = offered {
            let from = match name {
                "copies" => copies.from,
                "duplex" => duplex.from,
                "paper" => paper.from,
                _ => ranges.from,
            };
            outcome.say(format!(
                "the dialog is offered {name} {offered} ({})",
                from.word()
            ));
        }
    }
    let pages = u32::try_from(page_count).unwrap_or(u32::MAX);
    let request = print_windows::dialog::Request {
        printer: destination.printer.clone(),
        seed: Seed {
            copies: copies.value,
            collate: None,
            duplex: duplex.value,
            paper: paper.value,
        },
        pages,
        ranges: offered_ranges(ranges.value.as_deref(), pages),
    };
    let choice = match print_windows::choose(&request) {
        Ok(DialogAnswer::Print(choice)) => choice,
        Ok(DialogAnswer::Cancelled) => {
            return Err((
                Status::Cancelled,
                "the print dialog was cancelled, and nothing was printed".to_owned(),
            ));
        }
        Err(error) => {
            return Err((
                Status::Unsent,
                format!("the print dialog did not open: {error}"),
            ));
        }
    };
    outcome.say(format!("printer: {} (the dialog)", choice.printer));
    outcome.say(queue_line("the dialog's DEVMODE", choice.fields, None));
    let stated = choice.fields.settings();
    Ok(Plan {
        ranges: match chosen_ranges(choice.ranges.as_deref()) {
            Some(picked) => answered(Some(picked)),
            // All: every page, which is the dialog's answer too.
            None => Chosen {
                value: None,
                from: Source::Dialog,
            },
        },
        copies: answered(stated.copies),
        duplex: answered(stated.duplex),
        paper: answered(stated.paper),
        collate: answered(stated.collate),
        dpi: resolution(
            options.dpi,
            Some((choice.fields, choice.resolutions.as_slice())),
        ),
        printer: Some(choice.printer),
        devmode: Some(choice.devmode),
    })
}

/// The resolution fallback regions are drawn at (ADR 4545): `--dpi`, else the printer's own, else
/// RFC 0017 section 2.3's column.
fn resolution(
    option: Option<f32>,
    printer: Option<(Devmode, &[(i32, i32)])>,
) -> (f32, &'static str) {
    if let Some(dpi) = option {
        return (dpi, "option");
    }
    match printer.and_then(|(devmode, listed)| fallback_dpi(devmode.resolution(), listed)) {
        Some(dpi) => (dpi, "the printer's, held to 150-600"),
        None => (DPI, "the printer states none; RFC 0017 section 2.3's 300"),
    }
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

/// ADR 4512's one decision for the job. A silent job never asks; under `--choose` an `ask` — or
/// no level stated — becomes one system question after the dialog, every loss in it (ADR 4542),
/// and every Table 22 restriction [`start`] held for it (ADR 4569).
fn decide(
    losses: Vec<Loss>,
    asked: &[String],
    level: Option<Level>,
    mode: Mode,
    outcome: &mut Outcome,
) -> Result<(), Stop> {
    match with_restrictions(print_job::job::decide(losses, level, mode), asked) {
        Decision::Print { said, warned } => {
            for loss in &said {
                outcome.say(format!("printed with a loss: {}", loss.sentence));
            }
            if warned && !said.is_empty() {
                outcome.status = Status::Warned;
            }
            Ok(())
        }
        Decision::Ask(losses) => {
            let answer = print_windows::ask(
                "quorra-print",
                question(asked, &losses),
                &detail(asked, &losses),
            );
            // A no to a question that named a restriction is the restriction's refusal, status 4;
            // one that named only losses is theirs, status 5.
            let refused = if asked.is_empty() {
                Status::Refused
            } else {
                Status::Restricted
            };
            match answer {
                Ok(true) => {
                    for note in asked {
                        outcome.say(format!(
                            "printed past a restriction, as the reader answered: {note}"
                        ));
                    }
                    for loss in &losses {
                        outcome.say(format!(
                            "printed with a loss, as the reader answered: {}",
                            loss.sentence
                        ));
                    }
                    outcome.status = Status::Warned;
                    Ok(())
                }
                Ok(false) => refuse(&losses, outcome, refused, "the reader answered no"),
                Err(error) => refuse(
                    &losses,
                    outcome,
                    refused,
                    &format!("the question could not be put: {error}"),
                ),
            }
        }
        Decision::Refuse(losses) => {
            let status = if level == Some(Level::On) {
                Status::Restricted
            } else {
                Status::Refused
            };
            refuse(
                &losses,
                outcome,
                status,
                "a silent job refuses a page that would print without a mark; \
                 --restrictions=warn prints it and says each, and --choose asks",
            )
        }
    }
}

/// The losses' decision with the restrictions [`start`] held for the question: a restriction the
/// viewer asked about is asked about whatever the losses decided, so a job that would have printed
/// asks, and one that would have asked asks about both. The losses' refusal stands; it is
/// reachable only at `on`, where the viewer refuses rather than asks (ADR 4569).
fn with_restrictions(decision: Decision, asked: &[String]) -> Decision {
    match decision {
        Decision::Print { said, .. } if !asked.is_empty() => Decision::Ask(said),
        decided => decided,
    }
}

/// The question's one line: what a yes prints past.
fn question(asked: &[String], losses: &[Loss]) -> &'static str {
    match (asked.is_empty(), losses.is_empty()) {
        (false, true) => "Print past the document's restrictions?",
        (false, false) => {
            "Print past the document's restrictions, and with these losses? Each loss is a mark \
             the printed page would not carry."
        }
        (true, _) => "Print with these losses? Each is a mark the printed page would not carry.",
    }
}

/// The question's detail: each restriction, then each loss, one to a line.
fn detail(asked: &[String], losses: &[Loss]) -> String {
    asked
        .iter()
        .map(|note| format!("Restriction: {note}"))
        .chain(losses.iter().map(|loss| loss.sentence.clone()))
        .collect::<Vec<_>>()
        .join("\n")
}

/// Each loss said as refused, and the job stopped with `status` and `why`.
fn refuse(losses: &[Loss], outcome: &mut Outcome, status: Status, why: &str) -> Result<(), Stop> {
    for loss in losses {
        outcome.say(format!("refused: {}", loss.sentence));
    }
    Err((status, why.to_owned()))
}

/// The package to the file `--dry-run` names, or to the queue — and, under `--wait`, followed
/// there until it ends.
fn deliver(path: &str, options: &Options, ready: &Ready, mut outcome: Outcome) -> Outcome {
    if let Some(out) = &options.dry_run {
        return match std::fs::write(out, &ready.package) {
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
    let Some(printer) = &ready.printer else {
        return outcome.end(Status::Unsent, "not spooled: no printer");
    };
    let name = std::path::Path::new(path).file_name().map_or_else(
        || path.to_owned(),
        |name| name.to_string_lossy().into_owned(),
    );
    let markup = ready.ticket.markup();
    let ticket = match &ready.devmode {
        Some(devmode) => JobTicket::Devmode(devmode),
        None => JobTicket::Markup(&markup),
    };
    if let Some(ceiling) = options.wait {
        outcome.say(format!(
            "waiting up to {} s for the job to leave the queue",
            ceiling.as_secs()
        ));
    }
    match print_windows::spool(&print_windows::Job {
        printer,
        name: &name,
        ticket,
        package: &ready.package,
        wait: options.wait,
    }) {
        Ok(spooled) => {
            outcome.say(format!(
                "spooled: {} pages as {:?} to {printer}{}",
                spooled.pages,
                spooled.target,
                spooled
                    .job
                    .map_or_else(String::new, |job| format!(", job {job}"))
            ));
            match spooled.waited {
                None => outcome,
                Some(Ended::Printed(how)) => {
                    outcome.say(format!("printed: {how}"));
                    outcome
                }
                Some(Ended::Failed(how)) => {
                    outcome.end(Status::Unsent, format!("not printed: {how}"))
                }
                Some(Ended::StillQueued(how)) => {
                    outcome.end(Status::StillQueued, format!("not yet printed: {how}"))
                }
            }
        }
        Err(error) => outcome.end(Status::Unsent, format!("not spooled: {error}")),
    }
}

/// One setting's report line, its value already worded.
fn setting(name: &str, value: Option<String>, from: Source) -> String {
    match value {
        Some(value) => format!("{name}: {value} ({})", from.word()),
        None => format!("{name}: {}", from.word()),
    }
}

/// A chosen setting's value worded by its `Debug` form, which is what each of these types prints.
fn worded<T: std::fmt::Debug>(chosen: &Chosen<T>) -> Option<String> {
    chosen.value.as_ref().map(|value| format!("{value:?}"))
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

/// The sentence an open that did not succeed is reported with, if it did not; `supplied` is
/// whether a password was given, which makes a second request for one a wrong password.
fn unopened(events: &[Event], supplied: bool) -> Option<String> {
    events.iter().find_map(|event| match event {
        Event::OpenFailed { reason, .. } => Some(format!("the document does not open: {reason}")),
        Event::PasswordRequired { .. } if supplied => Some(
            "the password read from standard input opens neither as the user's nor as the \
             owner's password (§7.6.4.1)"
                .to_owned(),
        ),
        Event::PasswordRequired { .. } => Some(
            "the document needs a password: --password-stdin reads it from standard input"
                .to_owned(),
        ),
        _ => None,
    })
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

    use crate::fixtures;

    /// `clear` under §7.6.4's standard security handler with an empty user password and Table 22's
    /// bit 3 clear: a document that opens and asserts that it may not be printed.
    fn unprintable(clear: &[u8]) -> Vec<u8> {
        use pdf_syntax::serialize::{Assembly, Form, Options};
        let source =
            pdf_syntax::Document::open_with_limits(clear.to_vec(), pdf_syntax::Limits::DEFAULT)
                .expect("the fixture opens");
        let mut assembly = Assembly::new(vec![&source]);
        for number in 1..=64 {
            let id = pdf_syntax::ObjectId::new(number, 0);
            if matches!(source.get(id), pdf_syntax::Object::Null) {
                break;
            }
            assembly.copy(0, id).expect("the assembly takes it");
        }
        assembly.set_root(pdf_syntax::ObjectId::new(1, 0));
        let mut out = Vec::new();
        pdf_syntax::serialize_encrypted(
            &assembly,
            pdf_syntax::Version { major: 1, minor: 7 },
            Options::new(Form::of(&source)),
            &pdf_syntax::Protection {
                user_password: "",
                owner_password: "the owner's",
                access: pdf_syntax::Access {
                    print: false,
                    ..pdf_syntax::Access::ALL
                },
                encrypt_metadata: true,
            },
            &mut pdf_syntax::SystemEntropy,
            &mut out,
        )
        .expect("the fixture is encrypted");
        out
    }

    /// A viewer holding `bytes` with print at the reader's `ask`.
    fn asking_viewer(bytes: Vec<u8>) -> Viewer {
        let mut viewer = Viewer::new(800, 800, 1.0);
        let policy = RestrictionPolicy::default()
            .with(Operation::Print, RestrictionLevel::Ask)
            .with(Operation::PrintFaithfully, RestrictionLevel::Ask);
        let events: Vec<Event> = viewer
            .handle(Command::Restrict(RestrictionScope::Window(policy)))
            .collect();
        settle(&mut viewer, events);
        let events: Vec<Event> = viewer
            .handle(Command::Open {
                id: DOCUMENT,
                bytes: bytes.into(),
                password: None,
                fragment: None,
            })
            .collect();
        settle(&mut viewer, events);
        viewer
    }

    /// Table 22's bit 3 at `ask` under `--choose` is held for the job's one question rather than
    /// refused (ADR 4569); a silent job, with nobody to ask, refuses it with status 4.
    #[test]
    fn a_restriction_at_ask_joins_the_question_under_choose_and_refuses_a_silent_job() {
        let bytes = unprintable(&fixtures::vector_page());
        let mut outcome = Outcome::new();
        let mut viewer = asking_viewer(bytes.clone());
        let started = start(&mut viewer, 72.0, Mode::Dialog, &mut outcome)
            .unwrap_or_else(|(_, line)| panic!("the dialog's job started: {line}"));
        assert_eq!(started.pages, 1);
        assert_eq!(
            started.asked.len(),
            1,
            "bit 3 alone is clear: {:?}",
            started.asked
        );
        assert!(
            matches!(viewer.query(Query::PrintPage(0)), Answer::PrintPage(_)),
            "the page is read for paper before the question"
        );

        let mut viewer = asking_viewer(bytes);
        let refused = start(&mut viewer, 72.0, Mode::Silent, &mut Outcome::new());
        assert!(matches!(refused, Err((Status::Restricted, _))));
    }

    /// The question asks wherever a restriction was held, names it before every loss, and a job
    /// with neither prints as the losses' decision said.
    #[test]
    fn the_one_question_names_each_restriction_and_every_loss() {
        let asked = vec!["printing is not permitted (Table 22, bit 3)".to_owned()];
        let loss = Loss {
            page: 0,
            sentence: "page 1: an annotation (object 6) was not drawn".to_owned(),
        };
        let printing = print_job::job::decide(Vec::new(), Some(Level::Ask), Mode::Dialog);
        assert_eq!(
            with_restrictions(printing.clone(), &asked),
            Decision::Ask(Vec::new())
        );
        assert_eq!(with_restrictions(printing.clone(), &[]), printing);
        let asking = print_job::job::decide(vec![loss.clone()], Some(Level::Ask), Mode::Dialog);
        assert_eq!(
            with_restrictions(asking, &asked),
            Decision::Ask(vec![loss.clone()])
        );
        assert_eq!(
            detail(&asked, std::slice::from_ref(&loss)),
            format!("Restriction: {}\n{}", asked[0], loss.sentence)
        );
        assert!(question(&asked, &[]).contains("restrictions"));
        assert!(question(&asked, std::slice::from_ref(&loss)).contains("losses"));
        assert!(!question(&[], std::slice::from_ref(&loss)).contains("restrictions"));
    }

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
