//! A printed page drawn off the toolkit's thread, where the reader can stop it (review 2392-Q04,
//! ADR 4127).
//!
//! **ADR 0668's argument, at the printer's resolution.** A window's toolkit thread is the one that
//! reads keys and repaints, so a page drawn on it takes the window with it for as long as it
//! draws, and leaves no thread from which a [`pdf_render::Interrupt`] could be raised. ADR 0668
//! moved the screen's drawing off that thread for a page written to draw for 27.6 s; a printed
//! page is the same display list drawn at the job's resolution, `(dpi / 72)²` times the pixels of
//! a page at 72 dpi, once for every page in the range. So each sheet is drawn here, on a thread of
//! its own under an interrupt the rasteriser reads once per command: the toolkit's loop keeps
//! turning while it draws, says which page of how many it is at, and a stop the reader asks for
//! raises the interrupt.
//!
//! What a toolkit does with the pixels — a `QPainter` on a `QPrinter`, a cairo context GTK hands
//! its `draw-page` signal — stays the toolkit's. What is the same in both is here: the draw, the
//! stop, and the sentences a page that did not print leaves behind (trap 5).

use std::sync::Arc;
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::time::Duration;

use pdf_render::{DisplayList, Interrupt, Raster, Rasterizer as _, TargetSpec};
use render_cpu::{CpuRasterError, CpuRasterizer};

/// How long a toolkit waits for a sheet before it turns its loop once more.
///
/// Short enough that a key or a cancel is read within a frame or two of being pressed, long enough
/// that a page which draws in tens of milliseconds is answered by the first wait.
pub const POLL: Duration = Duration::from_millis(20);

/// What became of one sheet's draw.
#[derive(Debug)]
pub enum Drawn {
    /// The page's pixels, row-major RGBA8 with no padding.
    Drawn(Raster),
    /// The reader stopped the job while this page was drawing; nothing of it is printed.
    Stopped,
    /// The rasteriser refused the page, in its words.
    Refused(String),
}

/// One page's marks being drawn at the job's resolution on a thread of its own.
#[derive(Debug)]
pub struct SheetDrawing {
    /// Raised by [`Self::stop`], and read by the rasteriser once per command.
    interrupt: Interrupt,
    /// The thread's one answer.
    answer: Receiver<Result<Raster, CpuRasterError>>,
    /// The answer, once it has come.
    drawn: Option<Drawn>,
}

impl SheetDrawing {
    /// Starts drawing `list` onto `target` on a thread of its own.
    ///
    /// Where the operating system refuses a thread, the sheet is refused at once and says so,
    /// rather than drawn on the toolkit's thread after all: that is the shape this type exists
    /// to remove.
    #[must_use]
    pub fn start(list: Arc<DisplayList>, target: TargetSpec) -> Self {
        let interrupt = Interrupt::new();
        let (sending, answer) = mpsc::channel();
        let raised = interrupt.clone();
        let spawned = std::thread::Builder::new()
            .name("print-sheet".to_owned())
            .spawn(move || {
                let drawn = CpuRasterizer::new()
                    .interruptible(raised)
                    .rasterize(&list, target);
                // A job that has gone has nobody to hand the sheet to.
                let _ = sending.send(drawn);
            });
        let drawn = spawned
            .err()
            .map(|error| Drawn::Refused(format!("no thread could be started to draw it: {error}")));
        Self {
            interrupt,
            answer,
            drawn,
        }
    }

    /// Asks the draw to stop at its next command. Idempotent; harmless once the sheet is drawn.
    pub fn stop(&self) {
        self.interrupt.raise();
    }

    /// Waits at most `within` for the sheet, answering whether it has finished — drawn, stopped
    /// or refused — so that [`Self::finish`] will not wait.
    pub fn wait_within(&mut self, within: Duration) -> bool {
        if self.drawn.is_some() {
            return true;
        }
        match self.answer.recv_timeout(within) {
            Ok(drawn) => {
                self.drawn = Some(self.judged(drawn));
                true
            }
            Err(RecvTimeoutError::Timeout) => false,
            Err(RecvTimeoutError::Disconnected) => {
                self.drawn = Some(Drawn::Refused(
                    "the thread drawing it ended without an answer".to_owned(),
                ));
                true
            }
        }
    }

    /// What became of the sheet, waiting for it where it is still drawing.
    #[must_use]
    pub fn finish(mut self) -> Drawn {
        while !self.wait_within(POLL) {}
        // `wait_within` answered true, which it does only once `drawn` holds the answer.
        self.drawn.take().unwrap_or(Drawn::Stopped)
    }

    /// The rasteriser's answer, as what became of the sheet.
    fn judged(&self, drawn: Result<Raster, CpuRasterError>) -> Drawn {
        match drawn {
            Ok(raster) => Drawn::Drawn(raster),
            Err(CpuRasterError::Target(pdf_render::BackendError::Interrupted)) => Drawn::Stopped,
            // A draw that finished in the moment the stop was asked is still a page the reader
            // stopped: what they asked for is that nothing more prints.
            Err(_) if self.interrupt.raised() => Drawn::Stopped,
            Err(refusal) => Drawn::Refused(refusal.to_string()),
        }
    }
}

/// A sheet nobody waits for any longer — a job ended, a window closed — is not worth the processor
/// time and the raster's memory, so letting go of it stops its draw.
impl Drop for SheetDrawing {
    fn drop(&mut self) {
        self.interrupt.raise();
    }
}

/// One page of a job as the core answered it, drawing — the part of a print job the two toolkit
/// windows share.
#[derive(Debug)]
pub struct PrintingPage {
    /// The core's answer for the page: its marks, its target and what it already reports.
    printed: Box<viewer_core::PrintPage>,
    /// The draw, where the page has a target to draw onto.
    drawing: Option<SheetDrawing>,
}

/// A page of a job once its draw is over.
#[derive(Debug)]
pub struct PrintedSheet {
    /// Which page, zero-based.
    pub page: usize,
    /// Its pixels, where it was drawn.
    pub raster: Option<Raster>,
    /// Every sentence the page leaves: the core's reports, what its draw met afterwards, and why
    /// it did not print where it did not.
    pub reports: Vec<String>,
    /// Whether the reader stopped the job while this page was drawing.
    pub stopped: bool,
}

impl PrintingPage {
    /// Starts drawing the page `Query::PrintPage` answered with.
    #[must_use]
    pub fn start(printed: Box<viewer_core::PrintPage>) -> Self {
        let drawing = printed
            .target
            .map(|target| SheetDrawing::start(Arc::clone(&printed.list), target));
        Self { printed, drawing }
    }

    /// Asks the draw to stop at its next command.
    pub fn stop(&self) {
        if let Some(drawing) = &self.drawing {
            drawing.stop();
        }
    }

    /// Waits at most `within`, answering whether the page's draw is over.
    pub fn wait_within(&mut self, within: Duration) -> bool {
        self.drawing
            .as_mut()
            .is_none_or(|drawing| drawing.wait_within(within))
    }

    /// The page once its draw is over, waiting for it where it is still drawing.
    #[must_use]
    pub fn finish(self) -> PrintedSheet {
        let Self { printed, drawing } = self;
        let page = printed.page;
        let mut reports = printed.reports.clone();
        let Some(drawing) = drawing else {
            // No target: the core's reports already say why (`viewer_core::PrintPage::target`).
            return PrintedSheet {
                page,
                raster: None,
                reports,
                stopped: false,
            };
        };
        let drawn = drawing.finish();
        if matches!(drawn, Drawn::Stopped) {
            return PrintedSheet {
                page,
                raster: None,
                reports,
                stopped: true,
            };
        }
        // A type 1 shading's grid is evaluated in that draw, a refused one's in part, after the
        // reports were worded, so what its programs met is asked of the page now (ADR 3122).
        reports.extend(printed.faults_after_drawing());
        let raster = match drawn {
            Drawn::Drawn(raster) => Some(raster),
            Drawn::Refused(refusal) => {
                reports.push(format!(
                    "page {} did not print: {refusal}",
                    page.saturating_add(1)
                ));
                None
            }
            Drawn::Stopped => None,
        };
        PrintedSheet {
            page,
            raster,
            reports,
            stopped: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::time::{Duration, Instant};

    use pdf_render::{
        BlendMode, Color, Command as Mark, DisplayList, FillRule, Paint, Path, PathCommand, Point,
        Size, TargetSpec, Transform,
    };

    use super::{Drawn, SheetDrawing};

    /// A US Letter page that costs as much to draw as `fills` fills of the whole page: what a page
    /// costs is chosen by choosing how many commands to state (ADR 0650), and nothing bounds that.
    fn costly(fills: usize) -> Arc<DisplayList> {
        let size = Size {
            width: 612.0,
            height: 792.0,
        };
        let mut list = DisplayList::new(size);
        let mut path = Path::new();
        path.push(PathCommand::MoveTo(Point::new(0.0, 0.0)));
        path.push(PathCommand::LineTo(Point::new(size.width, 0.0)));
        path.push(PathCommand::LineTo(Point::new(size.width, size.height)));
        path.push(PathCommand::LineTo(Point::new(0.0, size.height)));
        path.push(PathCommand::Close);
        let path = Arc::new(path);
        for _ in 0..fills {
            list.push(Mark::Fill {
                path: Arc::clone(&path),
                transform: Transform::IDENTITY,
                paint: Paint::Solid(Color::rgb(0.1, 0.25, 0.5)),
                fill_rule: FillRule::NonZero,
                clip: None,
                mask: None,
                blend: BlendMode::Normal,
            });
        }
        Arc::new(list)
    }

    /// The page at 300 dpi, a printer's resolution (`super::super::DEFAULT_DPI`).
    fn at_300_dpi() -> TargetSpec {
        let scale = 300.0 / 72.0;
        TargetSpec {
            width: 2550,
            height: 3300,
            transform: Transform::scale(scale, scale),
        }
    }

    /// **A sheet that draws for longer than a 200 ms budget is drawn off the calling thread, and
    /// a stop asked 50 ms in ends it as stopped, not printed, within 100 ms of the stop** (review
    /// 2392-Q04). The calibration is the same list drawn whole, which is how the test knows the
    /// page is past the budget on this machine rather than assuming it.
    #[test]
    fn a_sheet_past_its_budget_is_stopped_from_the_toolkits_thread() {
        let list = costly(400);
        let began = Instant::now();
        let whole = SheetDrawing::start(Arc::clone(&list), at_300_dpi()).finish();
        let costs = began.elapsed();
        assert!(matches!(whole, Drawn::Drawn(_)), "{whole:?}");
        assert!(
            costs > Duration::from_millis(200),
            "the calibration page drew in {costs:?}, inside the budget it is meant to pass"
        );

        let asked = Instant::now();
        let mut drawing = SheetDrawing::start(list, at_300_dpi());
        assert!(
            asked.elapsed() < Duration::from_millis(50),
            "starting the sheet took {:?}: it drew on the calling thread",
            asked.elapsed()
        );
        assert!(
            !drawing.wait_within(Duration::from_millis(50)),
            "the page was not still drawing 50 ms in"
        );
        let raised = Instant::now();
        drawing.stop();
        let mut over = false;
        while !over && raised.elapsed() < Duration::from_millis(100) {
            over = drawing.wait_within(Duration::from_millis(5));
        }
        let stopped_in = raised.elapsed();
        assert!(over, "the stop had not ended the draw after {stopped_in:?}");
        let drawn = drawing.finish();
        assert!(
            matches!(drawn, Drawn::Stopped),
            "a stopped sheet is stopped, not printed: {drawn:?}"
        );
    }
}
