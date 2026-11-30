//! The pictures a toolkit's window shows itself — GTK's, through
//! [`crate::native_window::WindowState`] — around one [`VideoPlayer`] made at the first clip, each
//! picture converted on the processor (RFC 0015 section 6, round 6; ADR 3545).
//!
//! What is the window's and not the player's: the picture it holds up now, converted by
//! [`super::on_the_processor`] — the oracle's own conversion, because a toolkit window that draws
//! with its own widgets has no texture of this program's to keep a picture in — and when it looks
//! again. The toolkit places the picture over the screen annotation that `viewer_core::Query::Screen`
//! answers with, and asks [`Pictures::look`] at [`Pictures::next_look`].

use std::path::PathBuf;
use std::time::Instant;

use pdf_syntax::ObjectId;
use viewer_core::{DocumentId, MediaOperation};

use super::{Posters, Seen, Shown, VideoPlayer};
use crate::sound::Wake;

/// What one look at the player found.
#[derive(Debug, Default)]
pub struct Looked {
    /// What the player said since the last look, oldest first.
    pub said: Vec<Seen>,
    /// Whether the picture held up changed — a new one, or none where there was one — so that the
    /// window redraws it.
    pub changed: bool,
    /// What the core is owed about the annotation the clip in hand is associated with
    /// ([`VideoPlayer::told`], ADR 3889), for the window to dispatch.
    pub told: Vec<viewer_core::Command>,
}

/// A window's clip pictures: none, and no thread or worker, until the first (`CLAUDE.md`'s
/// startup rules).
#[derive(Debug, Default)]
pub struct Pictures {
    /// The media worker, where the window names it; otherwise the one beside this executable.
    worker: Option<PathBuf>,
    /// The player, from the first clip on.
    player: Option<VideoPlayer>,
    /// The picture held up, converted, while a clip is in hand.
    raster: Option<pdf_render::Raster>,
    /// Table 306's posters retrieved from their movie files (ADR 3609).
    posters: Posters,
}

impl Pictures {
    /// The same, decoding with the worker `program` rather than the one beside this executable.
    #[must_use]
    pub fn with_worker(mut self, program: PathBuf) -> Self {
        self.posters = std::mem::take(&mut self.posters).with_worker(program.clone());
        self.worker = Some(program);
        self
    }

    /// `viewer_core::Event::Poster`: the movie's first picture decoded beside the window and drawn
    /// over its annotation while the movie is not playing. The first poster starts the posters'
    /// thread, with `wake` as what wakes the window's loop; later ones do not call it.
    pub fn poster(&mut self, asked: super::poster::Asked, wake: impl FnOnce() -> Wake) {
        self.posters.ask(asked, wake);
    }

    /// The posters shown now: every one decoded, but the one of a movie that is playing, whose
    /// pictures stand in its place.
    pub fn posters(&self) -> impl Iterator<Item = super::poster::Poster<'_>> {
        let playing = self.player.as_ref().and_then(VideoPlayer::screen);
        self.posters
            .shown()
            .filter(move |poster| playing != Some((poster.document, poster.annotation)))
    }

    /// Shows `shown` in place of the clip in hand, its pictures following `sound` — the clip's
    /// sound as [`crate::sound::Sounds::listening`] answers it — where it has one (ADR
    /// 3555). The first clip makes the player, with `wake` as what wakes the window's loop from the
    /// decoding thread; later clips do not call it.
    pub fn play(
        &mut self,
        shown: Shown,
        sound: Option<crate::sound::Listening>,
        wake: impl FnOnce() -> Wake,
    ) {
        let worker = self.worker.clone();
        let player = self.player.get_or_insert_with(|| {
            let player = VideoPlayer::new(wake());
            match worker {
                Some(program) => player.with_worker(program),
                None => player,
            }
        });
        player.play_beside(shown, sound);
    }

    /// Escape: stops the clip in hand and answers whether there was one, so that a window with
    /// none leaves the key to its key table.
    pub fn stop(&mut self) -> bool {
        match self.player.as_mut() {
            Some(player) if player.in_hand() => {
                player.stop();
                true
            }
            _ => false,
        }
    }

    /// Space: shows the clip held at its start (Table 291's `/A` false) or paused, and answers
    /// whether there was one.
    pub fn resume(&mut self) -> bool {
        self.player.as_mut().is_some_and(VideoPlayer::resume)
    }

    /// §12.6.4.14's stop, pause or resume of the clip associated with `annotation` in `document`;
    /// answers whether it acted ([`VideoPlayer::operate`]).
    pub fn operate(
        &mut self,
        document: DocumentId,
        annotation: ObjectId,
        operation: MediaOperation,
    ) -> bool {
        self.player
            .as_mut()
            .is_some_and(|player| player.operate(document, annotation, operation))
    }

    /// `document` closed: its clip stops.
    pub fn closed(&mut self, document: DocumentId) {
        if let Some(player) = self.player.as_mut() {
            player.closed(document);
        }
        self.posters.closed(document);
    }

    /// The window is closing: the decoding thread ends and the worker with it.
    pub fn end(&mut self) {
        self.player = None;
        self.raster = None;
        self.posters = Posters::default();
    }

    /// Whether a clip is in hand, showing or paused: what Escape stops.
    #[must_use]
    pub fn in_hand(&self) -> bool {
        self.player.as_ref().is_some_and(VideoPlayer::in_hand)
    }

    /// Whether a synchronous movie holds the reader ([`VideoPlayer::holds_the_reader`]).
    #[must_use]
    pub fn holds_the_reader(&self) -> bool {
        self.player
            .as_ref()
            .is_some_and(VideoPlayer::holds_the_reader)
    }

    /// Takes the newest picture whose time has come and converts it, and what the player said.
    /// Never waits.
    pub fn look(&mut self, now: Instant) -> Looked {
        let posted = self.posters.look();
        let mut looked = self.look_at_the_player(now);
        looked.said.extend(self.posters.seen());
        if let Some(player) = self.player.as_mut() {
            looked.told = player.told();
        }
        looked.changed |= posted;
        looked
    }

    /// [`Self::look`]'s half for the clip in hand.
    fn look_at_the_player(&mut self, now: Instant) -> Looked {
        let Some(player) = self.player.as_mut() else {
            return Looked::default();
        };
        let mut changed = false;
        let due = player.due(now);
        if due.is_some() && player.withholds_pictures() {
            // Table 344's snapshot stands in the pictures' place: none is converted, and the look
            // still counts as a change, so the controller bar over the image moves with the clip
            // (ADR 4080).
            self.raster = None;
            changed = true;
        } else if let Some(frame) = due {
            match super::on_the_processor(&frame) {
                Ok(raster) => {
                    self.raster = Some(raster);
                    changed = true;
                }
                // The planes the worker's own size bound already admitted; refused all the same
                // rather than drawn wrong, and the clip ends with the reason.
                Err(refused) => {
                    player.stop();
                    let mut said = player.seen();
                    said.push(Seen::Refused(format!(
                        "a picture was not shown, because {refused}"
                    )));
                    self.raster = None;
                    return Looked {
                        said,
                        changed: true,
                        told: Vec::new(),
                    };
                }
            }
        }
        if !player.holds_a_picture() && self.raster.take().is_some() {
            changed = true;
        }
        Looked {
            said: player.seen(),
            changed,
            told: Vec::new(),
        }
    }

    /// When to look again: [`VideoPlayer::next_due`], `None` while nothing waits for a time.
    #[must_use]
    pub fn next_look(&self, now: Instant) -> Option<Instant> {
        let player = self.player.as_ref().and_then(|player| player.next_due(now));
        // A poster asked for is looked for on a timer as well as at the posters' thread's wake,
        // so one finished while the window's loop was inside a turn of its own is not left
        // waiting for the next event.
        match (player, self.poster_look(now)) {
            (Some(player), Some(poster)) => Some(player.min(poster)),
            (player, poster) => player.or(poster),
        }
    }

    /// When a window the posters' thread cannot wake looks again for a poster it asked for.
    fn poster_look(&self, now: Instant) -> Option<Instant> {
        self.posters
            .awaited()
            .then(|| now.checked_add(super::DECODING_LOOK))
            .flatten()
    }

    /// [`Self::next_look`] for a window the decoding thread cannot wake
    /// ([`VideoPlayer::next_due_unwoken`]): Qt's, which looks on its timer (ADR 3562).
    #[must_use]
    pub fn next_look_unwoken(&self, now: Instant) -> Option<Instant> {
        let player = self
            .player
            .as_ref()
            .and_then(|player| player.next_due_unwoken(now));
        match (player, self.poster_look(now)) {
            (Some(player), Some(poster)) => Some(player.min(poster)),
            (player, poster) => player.or(poster),
        }
    }

    /// Where the picture goes inside `quad`, the screen annotation in window pixels, by the clip's
    /// Table 291 `/F` ([`super::placed`]).
    #[must_use]
    pub fn placed(&self, quad: [f32; 8]) -> Option<super::Placed> {
        self.player.as_ref()?.placed(quad)
    }

    /// The window of its own the clip in hand is shown in, with its document and label
    /// ([`VideoPlayer::window`], ADR 3587).
    #[must_use]
    pub fn window(&self) -> Option<(DocumentId, &str, &pdf_model::media::Window)> {
        self.player.as_ref()?.window()
    }

    /// What a window of its own shows for the clip in hand, `inner` pixels of it, with the
    /// picture held up ([`VideoPlayer::window_picture`]).
    ///
    /// # Errors
    ///
    /// The rasteriser's refusal, as a sentence.
    #[must_use]
    pub fn window_picture(&self, inner: (u32, u32)) -> Option<Result<pdf_render::Raster, String>> {
        self.player
            .as_ref()?
            .window_picture(self.raster.as_ref(), inner)
    }

    /// The controller bar for the clip in hand, over its rectangle `quad` in window pixels, where
    /// the clip asks for one: the bar, and the quadrilateral along the rectangle's bottom it covers
    /// ([`super::controller::over`], ADR 3595).
    #[must_use]
    pub fn controller_bar(
        &self,
        quad: [f32; 8],
        now: Instant,
    ) -> Option<(pdf_render::Raster, [f32; 8])> {
        self.player.as_ref()?.controller_bar(quad, now)
    }

    /// What the controller bar shows at `now`, where the clip in hand asks for one
    /// ([`VideoPlayer::controller`]).
    #[must_use]
    pub fn controller(&self, now: Instant) -> Option<super::Controller> {
        self.player.as_ref()?.controller(now)
    }

    /// A press on the controller bar, `x` pixels from its left edge: the button pauses or resumes
    /// the clip. Answers whether it acted ([`VideoPlayer::press`]).
    pub fn press_bar(&mut self, x: u32) -> bool {
        self.player.as_mut().is_some_and(|player| player.press(x))
    }

    /// A pointer press at `point`, in the pixels `quad` — the clip's rectangle — is in: answers
    /// whether it fell on the controller bar, and acts on it there ([`VideoPlayer::press_over`]).
    pub fn press_over(&mut self, quad: [f32; 8], point: (f32, f32)) -> bool {
        self.player
            .as_mut()
            .is_some_and(|player| player.press_over(quad, point))
    }

    /// The wheel's travel `by` at `point`, both in the pixels `quad` — the clip's rectangle — is
    /// in: answers whether it was the picture's, an `/F 3` picture overflowing its rectangle, and
    /// scrolls the part shown there ([`VideoPlayer::scroll_over`], ADR 3901).
    pub fn scroll_over(&mut self, quad: [f32; 8], point: (f32, f32), by: (f32, f32)) -> bool {
        self.player
            .as_mut()
            .is_some_and(|player| player.scroll_over(quad, point, by))
    }

    /// The document and screen annotation the clip in hand plays in, whether or not a picture is
    /// held up there: where its controller bar goes, over the picture or over the snapshot that
    /// stands in the pictures' place ([`VideoPlayer::withholds_pictures`], ADR 4080).
    #[must_use]
    pub fn screen(&self) -> Option<(DocumentId, ObjectId)> {
        self.player.as_ref()?.screen()
    }

    /// The pictures of a window whose player is `player`, for the player's own tests.
    #[cfg(test)]
    pub(super) fn holding(player: VideoPlayer) -> Self {
        Self {
            player: Some(player),
            ..Self::default()
        }
    }

    /// The picture held up and the document and screen annotation it is drawn over; `None` while
    /// a snapshot stands in the pictures' place.
    #[must_use]
    pub fn picture(&self) -> Option<(&pdf_render::Raster, DocumentId, ObjectId)> {
        let raster = self.raster.as_ref()?;
        let (document, screen) = self.player.as_ref()?.screen()?;
        Some((raster, document, screen))
    }
}
