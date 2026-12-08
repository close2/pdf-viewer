//! The panels of one answer each — §12.3.3's outline, §8.11.4.3's layers, §12.4.3's threads and
//! §14.3.3's properties — asked of the worker's viewer and shown in the in-process window's own
//! notebook and trees (ADR 5189).
//!
//! The rows are `viewer_host::panel::rows`', which the in-process window reads from its own
//! viewer, so a panel says the same thing either side of the pipe; a press on a row is the same
//! command, sent to the worker. §12.3.4's miniatures and §7.11.4's files are the two panels this
//! window does not yet show: each is built from more than one answer, the miniatures from pixels
//! a page at a time and the files from a list whose bytes cross only when one is extracted, and
//! `doc/todo/15` names them.

use std::rc::Rc;

use gtk4::prelude::*;
use viewer_core::Command;
use viewer_host::panel::{self, RowAction, Tab};

use super::ConfinedWindow;

/// The panels this window shows, in the in-process window's order.
pub(super) const SHOWN: &[Tab] = &[Tab::Contents, Tab::Layers, Tab::Articles, Tab::Document];

/// How wide the panels beside the page are, in logical pixels.
const PANEL_WIDTH: i32 = 360;

/// The panels beside the page: the in-process window's notebook, hidden until the panel's key
/// shows it, so that a window opened without them has the page area's whole width.
#[derive(Debug)]
pub(super) struct Side {
    /// The notebook, one page per panel of [`SHOWN`].
    pub(super) notebook: gtk4::Notebook,
    /// One slot per panel of [`SHOWN`], in its order.
    pub(super) slots: Vec<gtk4::Box>,
    /// The panels' answers are wanted with the next exchange.
    pub(super) wanted: bool,
}

impl Side {
    /// The notebook, hidden, with an empty slot per panel.
    pub(super) fn new() -> Self {
        let (notebook, slots) = crate::host::panel_notebook(SHOWN);
        notebook.set_size_request(PANEL_WIDTH, -1);
        notebook.set_visible(false);
        Self {
            notebook,
            slots,
            wanted: false,
        }
    }

    /// The notebook beside `page`, in a box that takes the page's place.
    pub(super) fn beside(&self, page: &impl IsA<gtk4::Widget>) -> gtk4::Box {
        let beside = gtk4::Box::new(gtk4::Orientation::Horizontal, 0);
        beside.append(&self.notebook);
        beside.append(page);
        beside
    }
}

impl ConfinedWindow {
    /// The panel's key (`viewer_host::WindowAct::Panel`, `o`): shown, its answers asked for with
    /// the next exchange; hidden, nothing asked.
    pub(super) fn toggle_panels(&mut self) {
        let shown = !self.side.notebook.is_visible();
        self.side.notebook.set_visible(shown);
        if shown {
            self.want_panels();
        }
    }

    /// Asks for the panels' answers with the next exchange.
    fn want_panels(&mut self) {
        self.side.wanted = true;
        self.reask = true;
        self.send_held();
    }

    /// Builds every shown panel from the answers the last exchange carried, where it carried them.
    pub(super) fn build_panels(&mut self) {
        if !self.heard.has_panels() {
            return;
        }
        let act = self.row_sink();
        // The four panels shown here have no pictures; only §7.11.4's files have, and those are
        // not shown yet.
        let pictures: crate::tree::Previews = Rc::new(|_| None);
        for (tab, slot) in SHOWN.iter().zip(&self.side.slots) {
            while let Some(child) = slot.first_child() {
                slot.remove(&child);
            }
            let rows = panel::rows(*tab, &self.heard).unwrap_or_default();
            slot.append(&crate::tree::tree(&rows, &act, &pictures));
        }
    }

    /// What a press on a row sends: §12.3.3's item's destination or action and §8.11.4.3's group
    /// turned, as the in-process window's rows send them; a turned group asks for the panels
    /// again, since its own row's state is part of the answer.
    pub(super) fn row_sink(&self) -> Rc<dyn Fn(&RowAction)> {
        let me = self.me.clone();
        Rc::new(move |action| {
            let Some(this) = me.upgrade() else {
                return;
            };
            let mut this = this.borrow_mut();
            match action.clone() {
                RowAction::Activate(object) => this.dispatch(Command::Activate(object)),
                RowAction::Toggle { group, on, .. } => {
                    this.dispatch(Command::SetGroup { group, on });
                    this.want_panels();
                }
                // Only §7.11.4's files panel offers an extraction, and it is not shown here.
                RowAction::Extract { .. } | RowAction::Inert => {}
            }
        })
    }
}
