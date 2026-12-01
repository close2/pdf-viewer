//! The preferences dialogue: the annotation author and the document memo's budget (ADR 4191).

use gtk4::prelude::*;

use super::questions::closes_on_escape;
use super::{Host, with};

impl Host {
    /// The dialogue [`viewer_host::native_window::NativeWindow::offer_preferences`] asks for: two
    /// labelled entries holding what the window holds, and Set, which Enter in either entry
    /// presses. Escape and the close button leave both as they were.
    pub(super) fn put_up_the_preferences(&mut self) {
        let dialog = gtk4::Window::new();
        dialog.set_title(Some("Preferences"));
        dialog.set_modal(true);
        dialog.set_transient_for(Some(&self.ui.window));
        dialog.set_default_size(380, -1);
        let column = gtk4::Box::new(gtk4::Orientation::Vertical, 8);
        column.set_margin_top(12);
        column.set_margin_bottom(12);
        column.set_margin_start(12);
        column.set_margin_end(12);
        let author = labelled_entry(
            &column,
            "Your name on the annotations you add (empty for none)",
            &self.state.preferences.author_text(),
        );
        let memo = labelled_entry(
            &column,
            "Decoded images each document may keep, in MiB (0 for none)",
            &self.state.preferences.memo_text(),
        );
        memo.set_input_purpose(gtk4::InputPurpose::Digits);
        let set = gtk4::Button::with_label("Set");
        set.add_css_class("suggested-action");
        column.append(&set);
        dialog.set_child(Some(&column));

        let accept = {
            let me = self.me.clone();
            let dialogue = dialog.clone();
            let author = author.clone();
            let memo = memo.clone();
            move || {
                let (named, budget) = (author.text().to_string(), memo.text().to_string());
                dialogue.close();
                with(&me, |host| {
                    host.preferences_from_the_dialogue(&named, &budget);
                });
            }
        };
        let pressed = accept.clone();
        set.connect_clicked(move |_| pressed());
        let entered = accept.clone();
        author.connect_activate(move |_| entered());
        memo.connect_activate(move |_| accept());
        closes_on_escape(&dialog);
        dialog.present();
        author.grab_focus();
    }

    /// The dialogue's two entries as the reader left them, read by the one reading every window
    /// shares.
    pub(super) fn preferences_from_the_dialogue(&mut self, author: &str, memo: &str) {
        use viewer_host::native_window::NativeWindow;
        self.preferences_chosen(author, memo);
    }
}

/// A label above an entry holding `holding`, appended to `column`, with the label naming the
/// entry for a screen reader as well.
fn labelled_entry(column: &gtk4::Box, words: &str, holding: &str) -> gtk4::Entry {
    let label = gtk4::Label::new(Some(words));
    label.set_xalign(0.0);
    label.set_wrap(true);
    column.append(&label);
    let entry = gtk4::Entry::new();
    entry.set_text(holding);
    entry.update_relation(&[gtk4::accessible::Relation::LabelledBy(
        &[label.upcast_ref()],
    )]);
    column.append(&entry);
    entry
}
