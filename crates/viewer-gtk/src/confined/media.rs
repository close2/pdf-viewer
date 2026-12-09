//! Clause 13's media in the confined window: the worker's viewer raises `Event::Media`, and this
//! side decides it at the reader's media-files level, plays §13.3's sound through the same player
//! the in-process window has, or hands the clip to this machine's player (ADR 5334).
//!
//! **The decision and the player are the in-process window's.** `viewer_host::handing_here` and
//! `viewer_host::handing_without_helper` decide, `viewer_host::sound::Sounds` plays — its media
//! worker, `pdf-media-worker`, decodes the samples in a confinement of its own and its helper is
//! the only program that links an audio library (ADRs 3301, 3317, 3329) — and
//! `viewer_host::policy::hand_over_media_to` hands a clip over through the desktop portal. What
//! this process is given is the clip the worker's viewer read out of the document and the samples
//! the media worker decoded, never the document's bytes.
//!
//! **A clip's pictures are not shown here yet**: the window tells the worker's viewer it plays
//! sounds and does not show video (`Command::ShowsVideoHere` is never sent), so a clip with
//! pictures is judged as the in-process window would judge it for a window that shows none —
//! handed to this machine's player at the level — and §13.4's poster is not drawn
//! (`doc/todo/15`).

use std::cell::RefCell;
use std::rc::Rc;

use viewer_core::{MediaOperation, SoundData};
use viewer_host::native_window::Asked;

use super::{ConfinedWindow, DOCUMENT, Event};

/// A window's sounds: played here where the helper is beside this program, and handed on with the
/// reason where it is not (ADR 3417). A clip's pictures are not shown here yet.
pub(super) fn sounds() -> viewer_host::sound::Sounds {
    viewer_host::sound::Sounds::new().heard_by(viewer_host::sound::Hearing::of_a_playing_window())
}

impl ConfinedWindow {
    /// What the worker's viewer said that the event's own arms do not take: clause 13's clip,
    /// decided and played or handed over on this side, and otherwise a request this window does not
    /// yet serve, said once by the name `doc/todo/15` gives it.
    pub(super) fn media_or_unserved(&mut self, event: Event) {
        match event {
            Event::Media {
                content_type,
                media,
                sound,
                ..
            } => self.media(content_type.as_deref(), media, sound),
            Event::OperateMedia {
                annotation,
                operation,
                ..
            } => self.operate_media(annotation, operation),
            other => {
                let what = super::unserved(&other);
                if self.unserved.insert(what) {
                    eprintln!(
                        "note: the document asked for {what}, which the confined GTK window does \
                         not yet serve (doc/todo/15); open it without --confined for it"
                    );
                }
            }
        }
    }

    /// `Event::Media`: the clip decided at the reader's level by the in-process window's functions,
    /// and played here, handed over, asked about or refused.
    fn media(
        &mut self,
        content_type: Option<&str>,
        media: viewer_core::Media,
        sound: Option<Box<SoundData>>,
    ) {
        let label = self.name.clone();
        let hearing = self.sounds.hearing();
        let missing = hearing
            .missing()
            .map(str::to_owned)
            .filter(|_| viewer_host::is_a_sound(content_type, sound.is_some()));
        let plays_here = hearing.plays_here();
        let directory = self.path.parent().map(std::path::Path::to_owned);
        let level = self.confining.media_files;
        let decided = if let Some(missing) = &missing {
            // No helper to play it through: handed on as a window that plays nothing hands it, and
            // said (ADR 3417).
            viewer_host::handing_without_helper(
                &label,
                directory.as_deref(),
                content_type,
                media,
                missing,
                level,
            )
        } else {
            let sound = sound.filter(|_| plays_here).map(|sound| *sound);
            viewer_host::handing_here(
                &label,
                directory.as_deref(),
                content_type,
                media,
                sound,
                level,
            )
        };
        if missing.is_some() && matches!(decided, viewer_host::Handing::Hand { .. }) {
            self.sounds.handed_on();
            self.retitle();
        }
        match decided {
            viewer_host::Handing::Hand {
                handed: viewer_host::Handed::Here { name, sound },
                note,
            } => self.play_here(&name, sound, note.as_ref()),
            viewer_host::Handing::Hand { handed, note } => {
                self.hand_media_over(&handed, note.as_ref());
            }
            viewer_host::Handing::Ask { handed, question } => {
                self.ask_about_media(handed, &question);
            }
            viewer_host::Handing::Refuse(said) => self.say(&said),
        }
    }

    /// The level's question, in the in-process window's dialogue; the answer plays the sound or
    /// hands the clip over, or says the clip declined (`viewer_host::policy::media_declined`).
    fn ask_about_media(&mut self, handed: viewer_host::Handed, question: &viewer_host::Question) {
        let me = self.me.clone();
        let title = Asked::Media {
            id: DOCUMENT,
            handed: handed.clone(),
        }
        .subject()
        .title();
        // The dialogue's answer is called once; the clip is taken out of its cell then.
        let handed = RefCell::new(Some(handed));
        crate::host::question_window(
            &self.window,
            title,
            question,
            Rc::new(move |proceed| {
                let (Some(this), Some(handed)) = (me.upgrade(), handed.borrow_mut().take()) else {
                    return;
                };
                let mut this = this.borrow_mut();
                if !proceed {
                    let said = viewer_host::policy::media_declined(&this.name, &handed);
                    this.say(&said);
                    return;
                }
                match handed {
                    viewer_host::Handed::Here { name, sound } => {
                        this.play_here(&name, sound, None);
                    }
                    handed => this.hand_media_over(&handed, None),
                }
            }),
        );
    }

    /// §13.3's sound the level or the reader let through, played by this window's player, which the
    /// first sound makes with the courier's wake (ADR 3329). A sound in another tab stops, since
    /// one window plays one sound in place of whatever sounds, as the in-process window's single
    /// player does.
    fn play_here(&mut self, name: &str, sound: SoundData, note: Option<&viewer_host::Said>) {
        self.strip.hush_all_but(&self.column);
        let label = format!("{}: the sound {name:?}", self.name);
        self.sounds.play(
            viewer_host::sound::Played {
                document: DOCUMENT,
                label: label.clone(),
                sound,
            },
            || Box::new(super::wake),
        );
        if let Some(note) = note {
            self.tell(&note.clone().after(&format!("{label} ")));
        }
        self.retitle();
    }

    /// Hands a clip the level or the reader let through to this machine's player through the
    /// desktop portal, and says what became of it; a call that fails after it was made is said at
    /// the next look ([`Self::take_the_sounds`], ADR 3219).
    fn hand_media_over(&mut self, handed: &viewer_host::Handed, note: Option<&viewer_host::Said>) {
        let portal = self.portal_calls.portal();
        let said = viewer_host::policy::hand_over_media_to(&self.name, handed, note, &portal);
        self.tell(&said);
        self.keep_polling();
    }

    /// `Event::OperateMedia`: §12.6.4.14's stop, pause or resume of the rendition associated with
    /// `annotation`, by the player where it has that sound in hand, and the clause's "there is no
    /// effect" said otherwise (ADR 3433).
    fn operate_media(&mut self, annotation: pdf_syntax::ObjectId, operation: MediaOperation) {
        if let Some(said) = self.sounds.operate(DOCUMENT, annotation, operation) {
            let said = format!("{}: {said}", self.name);
            self.say(&said);
        }
    }

    /// What the player and the portal said since the last look: each sentence said, Table 294's
    /// `/W` 3 repaint sent to the worker's viewer, and the title brought up to date.
    pub(super) fn take_the_sounds(&mut self) {
        for failed in self.portal_calls.collect() {
            self.say(&failed);
        }
        let heard = self.sounds.heard();
        if heard.is_empty() {
            return;
        }
        for said in &heard {
            self.say(said.sentence());
        }
        for command in self.sounds.repainted() {
            self.dispatch(command);
        }
        self.retitle();
    }

    /// Escape's first meaning while a sound sounds: the sound stops, and the worker is kept.
    pub(super) fn stop_the_sound(&mut self) -> bool {
        let stopped = self.sounds.stop();
        if stopped {
            self.retitle();
        }
        stopped
    }
}
