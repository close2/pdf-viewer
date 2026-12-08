//! §12.7's controls and §12.5.6.14's windows over the confined window's pages, from what the
//! worker answered (ADRs 5141, 5142).
//!
//! **The controls are the in-process window's own**: [`crate::controls::build_all`] builds them
//! from `Query::Fields`' answer, [`crate::controls::place`] puts them over their widgets and
//! writes the field's value back, and a person's change comes back as the same
//! [`FieldChange`]s, sent to the worker's viewer as the same commands — `Edit::SetField` through
//! [`viewer_host::TypedPaths`], `Command::CommitField`, `Command::CancelField`, and
//! `Command::OpeningList` before a drop-down's list is displayed. The answer is the worker's:
//! the value the field *took* (§12.7.5.3's truncation, ADR 0197) and the appearance §12.7.4.3
//! made of it come back with the next exchange, the value in [`super::Heard`] and the
//! appearance in the frame, so this window shows what the document now holds and never what it
//! guessed.
//!
//! **The controls are the overlay's own children, placed by `get-child-position`**, where the
//! in-process window puts them in the `GtkFixed` its pages are in. The pointer's gestures are on
//! the page area here (ADR 5101), and a `GtkFixed` over that area would take every press for
//! itself, since GTK picks a widget by its whole box; a control placed by the overlay is picked
//! only where it is, so a press beside one still reaches the page.
//!
//! §12.5.6.14's windows go in a layer that takes no pointer, as the in-process window's do; a
//! press on the annotation that owns one reaches the worker's viewer as `Command::Pointer`, which
//! opens or closes it (§12.5.1), and the next exchange's `Query::Popups` shows it.

use std::cell::RefCell;
use std::rc::Rc;

use gtk4::glib;
use gtk4::prelude::*;
use pdf_model::view::QualifiedName;
use viewer_core::Command;

use super::ConfinedWindow;
use crate::controls::{self, FieldChange};

/// Where each control stands in the overlay, in logical pixels, which `get-child-position` reads.
pub(super) type Positions = Rc<RefCell<Vec<(gtk4::Widget, (f64, f64))>>>;

/// The overlay's placement of a control: its corner as [`Positions`] states it, at the size it asks
/// for, which [`controls::place`] made at least its widget's `/Rect`. `None` for every other child,
/// which the overlay places itself.
#[expect(
    clippy::cast_possible_truncation,
    reason = "a control's corner is inside or beside a window, far inside i32's range, and GTK \
              allocates in whole logical pixels"
)]
pub(super) fn position_of(
    positions: &Positions,
    child: &gtk4::Widget,
) -> Option<gtk4::gdk::Rectangle> {
    let positions = positions.borrow();
    let (_, (x, y)) = positions.iter().find(|(widget, _)| widget == child)?;
    let (minimum, _) = child.preferred_size();
    Some(gtk4::gdk::Rectangle::new(
        x.round() as i32,
        y.round() as i32,
        minimum.width(),
        minimum.height(),
    ))
}

impl ConfinedWindow {
    /// The controls over the page, from the fields the worker last named: rebuilt only where the
    /// fields or their widgets changed, for [`crate::Host`]'s reason — a rebuild takes the
    /// keyboard from a person typing — and moved every exchange.
    pub(super) fn place_fields(&mut self) {
        let fields = viewer_host::form::fields(&self.heard);
        if controls::stale(&self.placed, &fields) {
            for placed in self.placed.drain(..) {
                self.overlay.remove_overlay(&placed.widget);
            }
            self.positions.borrow_mut().clear();
            let change = self.field_sink();
            // No accessibility bridge is up in this window, so no control is described to one.
            self.placed = controls::build_all(&fields, false, &self.suppress, &change);
            for placed in &self.placed {
                self.overlay.add_overlay(&placed.widget);
                // Under §12.5.6.14's windows and the chrome layer, as in the in-process window.
                placed
                    .widget
                    .insert_before(&self.overlay, Some(&self.popups));
            }
            self.trace.say(
                viewer_host::trace::Topic::Panel,
                format_args!(
                    "{} field(s) on the page, {} control(s) placed from the worker's answer",
                    fields.len(),
                    self.placed.len()
                ),
            );
        }
        if self.placed.is_empty() {
            return;
        }
        let scale = self.viewport.map_or(1.0, |viewport| f64::from(viewport.2));
        let focused = GtkWindowExt::focus(&self.window);
        let mut positions = Vec::with_capacity(self.placed.len());
        let _fit = controls::place(
            &self.placed,
            &fields,
            (scale, focused.as_ref()),
            &self.suppress,
            |widget, at| positions.push((widget.clone(), at)),
        );
        *self.positions.borrow_mut() = positions;
        self.overlay.queue_allocate();
    }

    /// §12.5.6.14's open windows, from the worker's last answer: rebuilt where they changed, since
    /// a window holds no keyboard and no half-typed value (`Host::place_popups`' reason).
    pub(super) fn place_popups(&mut self) {
        let popups = viewer_host::popup::open(&self.heard);
        if popups == self.popups_shown {
            return;
        }
        while let Some(child) = self.popups.first_child() {
            self.popups.remove(&child);
        }
        let scale = self.viewport.map_or(1.0, |viewport| f64::from(viewport.2));
        let windows = viewer_host::popup::windows(&popups);
        for window in &windows {
            let (x, y, width, height) = window.place;
            let widget = crate::host::popup_widget(window);
            widget.set_size_request(
                crate::host::logical(f64::from(width), scale),
                crate::host::logical(f64::from(height), scale),
            );
            self.popups
                .put(&widget, f64::from(x) / scale, f64::from(y) / scale);
        }
        if !popups.is_empty() || !self.popups_shown.is_empty() {
            self.trace.say(
                viewer_host::trace::Topic::Panel,
                format_args!(
                    "{} of {} §12.5.6.14 popup window(s) placed from the worker's answer",
                    windows.len(),
                    popups.len()
                ),
            );
        }
        self.popups_shown = popups;
    }

    /// What a control does when a person changes it: the in-process window's commands, sent to
    /// the worker (`Host::field_sink`'s arms, ADR 5141).
    ///
    /// A change can arrive while this window is already borrowed — GTK emits a control's signal
    /// from inside a call this window made — and is then carried out from an idle, in order.
    fn field_sink(&self) -> Rc<dyn Fn(FieldChange)> {
        let me = self.me.clone();
        Rc::new(move |change| {
            let Some(this) = me.upgrade() else {
                return;
            };
            if let Ok(mut window) = this.try_borrow_mut() {
                window.field_changed(change);
                return;
            }
            let me = me.clone();
            glib::idle_add_local_once(move || {
                if let Some(this) = me.upgrade() {
                    this.borrow_mut().field_changed(change);
                }
            });
        })
    }

    /// One change to a control, as commands to the worker's viewer.
    pub(super) fn field_changed(&mut self, change: FieldChange) {
        match change {
            FieldChange::Set { field, value } => {
                // §12.7.5.3's file-select control takes a file at its commit, read on this side,
                // which is the reader's own file and not the document (ADR 3041).
                let control = self.control_of(&field);
                let edit = self.typed_paths.typed(control.as_ref(), &field, value);
                self.dispatch(Command::Edit(edit));
            }
            FieldChange::Commit { field, enter } => {
                let by = if enter {
                    viewer_core::Committing::Enter
                } else {
                    viewer_core::Committing::Unstated
                };
                let control = self.control_of(&field);
                let commit = self.typed_paths.commit(control.as_ref(), &field, by);
                if let Some(refusal) = &commit.refusal {
                    self.say(refusal);
                }
                for command in commit.commands {
                    self.dispatch(command);
                }
                if enter {
                    self.page_takes_the_keyboard();
                }
            }
            FieldChange::Cancel { field } => {
                self.typed_paths.cancel(&field);
                self.dispatch(Command::CancelField { field });
                self.page_takes_the_keyboard();
            }
            FieldChange::ListShown { field } => self.list_shown(field),
            FieldChange::Arrows { held } => self.tell_keys(held),
            FieldChange::Holds { .. } => self.place_fields(),
        }
    }

    /// The keyboard back to the page, from an idle: GTK finishes its own handling of the key that
    /// asked for it after this returns (`Host::field_sink`'s Enter).
    fn page_takes_the_keyboard(&self) {
        let area = self.area.clone();
        glib::idle_add_local_once(move || {
            area.grab_focus();
        });
    }

    /// Shift, Control and the arrow, told to the worker's viewer where they changed, for the
    /// script that reads them at the field's next event (ADRs 1762, 1786).
    fn tell_keys(&mut self, arrows: bool) {
        let Some(keys) = crate::host::keys_held(arrows) else {
            return;
        };
        if keys != self.keys_told {
            self.keys_told = keys;
            self.dispatch(Command::Keys(keys));
        }
    }

    /// The control placed for `field`, where one is.
    fn control_of(&self, field: &QualifiedName) -> Option<viewer_host::ControlKind> {
        self.placed
            .iter()
            .find(|placed| placed.key.0 == *field)
            .map(|placed| placed.kind.clone())
    }

    /// A drop-down's list became visible (ADR 2791): the display the worker granted, which runs
    /// XFA 3.3 page 392's `postOpen`, or a person asking, which is taken down and asked for.
    fn list_shown(&mut self, field: QualifiedName) {
        if self
            .list_granted
            .take_if(|granted| *granted == field)
            .is_some()
        {
            self.dispatch(Command::OpenedList { field });
            return;
        }
        if let Some(popover) = self.list_popover(&field) {
            popover.popdown();
        }
        self.dispatch(Command::OpeningList { field });
    }

    /// `Event::ListOpens`: the grant, the list shown from an idle because showing it reports the
    /// showing, which reaches this window again (`Host::open_list`'s reason).
    pub(super) fn open_list(&mut self, field: QualifiedName) {
        let Some(popover) = self.list_popover(&field) else {
            // The control went with an exchange since the press: the display failed, which page
            // 392 fires `postOpen` for too.
            self.dispatch(Command::OpenedList { field });
            return;
        };
        self.list_granted = Some(field);
        glib::idle_add_local_once(move || popover.popup());
    }

    /// The popover of the drop-down control placed for `field`, where one is.
    fn list_popover(&self, field: &QualifiedName) -> Option<gtk4::Popover> {
        self.placed
            .iter()
            .find(|placed| placed.key.0 == *field)
            .and_then(|placed| controls::descendant_popover(&placed.widget))
    }

    /// `Event::Dirty`: a value the worker's document now holds is not saved from this window, which
    /// is said once, as an unserved request is (`doc/todo/15`'s fourth item; ADR 5141).
    pub(super) fn dirtied(&mut self, dirty: bool) {
        if dirty && !self.unsaved_said {
            self.unsaved_said = true;
            self.say(UNSAVED);
        }
    }
}

/// What the window says the first time a fill leaves the document changed.
pub(super) const UNSAVED: &str = "the form's new values are held by the confined viewer and are not \
     saved from the confined GTK window yet (doc/todo/15); open the document without --confined to \
     save them";
