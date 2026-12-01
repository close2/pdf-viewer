//! The save chooser a refused update puts up: write a whole copy encrypted afresh, or leave the
//! document unsaved (ADRs 4172 and 4219).

use gtk4::prelude::*;

use super::questions::closes_on_escape;
use super::{Host, with};

impl Host {
    /// The dialogue [`viewer_host::native_window::NativeWindow::offer_fresh_copy`] asks for: the
    /// refusal and what the copy is, in [`viewer_host::saving::fresh_copy_question`]'s words, and
    /// two buttons. "Save a copy" asks for the copy; "Cancel", Escape and the close button leave
    /// the document unsaved and its edits in the window.
    pub(super) fn put_up_the_fresh_copy_chooser(&mut self, refusal: &str) {
        let dialog = gtk4::Window::new();
        dialog.set_title(Some("This file cannot take an update"));
        dialog.set_modal(true);
        dialog.set_transient_for(Some(&self.ui.window));
        dialog.set_default_size(420, -1);
        let column = gtk4::Box::new(gtk4::Orientation::Vertical, 8);
        column.set_margin_top(12);
        column.set_margin_bottom(12);
        column.set_margin_start(12);
        column.set_margin_end(12);
        let words = gtk4::Label::new(Some(&viewer_host::saving::fresh_copy_question(refusal)));
        words.set_wrap(true);
        words.set_xalign(0.0);
        words.set_max_width_chars(60);
        column.append(&words);
        let buttons = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
        buttons.set_halign(gtk4::Align::End);
        let cancel = gtk4::Button::with_label("Cancel");
        let copy = gtk4::Button::with_label("Save a copy");
        copy.add_css_class("suggested-action");
        buttons.append(&cancel);
        buttons.append(&copy);
        column.append(&buttons);
        dialog.set_child(Some(&column));

        {
            let dialogue = dialog.clone();
            cancel.connect_clicked(move |_| dialogue.close());
        }
        {
            let me = self.me.clone();
            let dialogue = dialog.clone();
            copy.connect_clicked(move |_| {
                dialogue.close();
                with(&me, Self::fresh_copy_from_the_chooser);
            });
        }
        closes_on_escape(&dialog);
        dialog.present();
        copy.grab_focus();
    }

    /// The chooser's "Save a copy", answered as every window answers it.
    pub(super) fn fresh_copy_from_the_chooser(&mut self) {
        use viewer_host::native_window::NativeWindow;
        self.fresh_copy_chosen();
    }
}
