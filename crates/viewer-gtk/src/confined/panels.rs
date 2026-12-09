//! The panels beside the page — §12.3.3's outline, §8.11.4.3's layers, §12.4.3's threads and
//! §14.3.3's properties of one answer each (ADR 5189), and §12.3.4's miniatures a page at a time
//! (ADR 5294) — asked of the worker's viewer and shown in the in-process window's own notebook,
//! trees and page list.
//!
//! The rows are `viewer_host::panel::rows`' and `viewer_host::page_entry`'s, which the in-process
//! window reads from its own viewer, so a panel says the same thing either side of the pipe; a
//! press on a row is the same command, sent to the worker. **A page's row is asked for when GTK
//! binds it**, as the in-process window decodes it then: the row answers
//! [`crate::pages::Answer::Busy`], its page goes out with the next exchange, and the list's own
//! retry draws it from what came back. §7.11.4's files are the panel this window does not yet
//! show — a list whose bytes cross only when one is extracted — and `doc/todo/15` names it.

use std::cell::RefCell;
use std::collections::BTreeSet;
use std::rc::Rc;

use gtk4::gdk;
use gtk4::prelude::*;
use viewer_core::{Command, PageTarget};
use viewer_host::panel::{self, RowAction, Tab};
use viewer_host::{Held, Miniatures};

use super::ConfinedWindow;
use crate::pages;

/// The panels this window shows, in the in-process window's order.
pub(super) const SHOWN: &[Tab] = &[
    Tab::Contents,
    Tab::Pages,
    Tab::Layers,
    Tab::Articles,
    Tab::Document,
];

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
    /// §12.3.4's rows the worker has answered, beside the window rather than in it so that a row
    /// GTK binds while the window is borrowed still finds its picture, as the in-process window
    /// keeps them; bounded by [`viewer_host::KEPT_MINIATURES`].
    pub(super) miniatures: Rc<RefCell<Miniatures<gdk::MemoryTexture>>>,
    /// The pages whose rows asked and have not been answered, which every batch asks about until
    /// one is.
    pub(super) wanted_pages: BTreeSet<usize>,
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
            miniatures: Rc::default(),
            wanted_pages: BTreeSet::new(),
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

    /// Builds every shown panel from the answers the last exchange carried, where it carried them;
    /// the page list is built afresh beside them, with the rows held before forgotten, as the
    /// in-process window forgets them when it builds its panels.
    pub(super) fn build_panels(&mut self) {
        if !self.heard.has_panels() {
            return;
        }
        let act = self.row_sink();
        // The four panels of rows have no pictures; only §7.11.4's files have, and those are not
        // shown yet.
        let pictures: crate::tree::Previews = Rc::new(|_| None);
        let count = self.at.as_ref().map_or(0, |(_, _, of)| *of);
        self.side.miniatures.borrow_mut().clear();
        self.side.wanted_pages.clear();
        let (row, show) = (self.page_sink(), self.show_page_sink());
        for (tab, slot) in SHOWN.iter().zip(&self.side.slots) {
            while let Some(child) = slot.first_child() {
                slot.remove(&child);
            }
            if *tab == Tab::Pages {
                // Appended here rather than on the idle queue, which the in-process window needs
                // because its rows read its viewer under its borrow: a row bound now is answered
                // `Busy` and asked again by the list itself.
                slot.append(&pages::page_list(count, &row, &show));
                continue;
            }
            let rows = panel::rows(*tab, &self.heard).unwrap_or_default();
            slot.append(&crate::tree::tree(&rows, &act, &pictures));
        }
    }

    /// Holds the rows this exchange answered, which the list's next ask for each draws.
    pub(super) fn hold_the_miniatures(&mut self) {
        let answered: Vec<usize> = self.heard.miniature_pages().collect();
        for page in answered {
            self.side.wanted_pages.remove(&page);
            let entry = viewer_host::page_entry(&self.heard, page);
            let picture = entry.thumbnail.as_ref().and_then(|image| {
                crate::page::thumbnail(image)
                    .inspect_err(|error| {
                        eprintln!("note: cannot show page {page}'s /Thumb: {error}");
                    })
                    .ok()
            });
            let _ = self.side.miniatures.borrow_mut().row(page, || Held {
                label: entry.label,
                picture,
            });
        }
    }

    /// §12.3.4: one page's label and miniature where the worker has answered for it, and
    /// otherwise `Busy` with the page asked for in the next exchange.
    pub(super) fn page_sink(&self) -> Rc<dyn Fn(usize) -> pages::Answer> {
        let me = self.me.clone();
        let held = Rc::clone(&self.side.miniatures);
        Rc::new(move |index| {
            let Some(this) = me.upgrade() else {
                return pages::Answer::Gone;
            };
            if let Some(row) = held.borrow().shared(index) {
                return pages::Answer::Row(row);
            }
            // A window held by the command that laid the list out asks on the row's next try.
            if let Ok(mut this) = this.try_borrow_mut()
                && this.side.wanted_pages.insert(index)
            {
                this.reask = true;
                this.send_held();
            }
            pages::Answer::Busy
        })
    }

    /// §12.3.4: "allowing the user to navigate to a page by clicking its thumbnail image", as the
    /// in-process window's list does.
    pub(super) fn show_page_sink(&self) -> Rc<dyn Fn(usize)> {
        let me = self.me.clone();
        Rc::new(move |index| {
            let Some(this) = me.upgrade() else {
                return;
            };
            if let Ok(mut this) = this.try_borrow_mut() {
                this.dispatch(Command::GoTo(PageTarget::Index(index)));
            }
        })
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
