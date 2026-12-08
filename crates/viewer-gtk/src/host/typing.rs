//! The language question: put once, at the first save that would state the language the person
//! types in (`doc/questions/A2092`, ADR 5125). Which save that is and what the answer does are
//! `viewer_host`'s; this is GTK's dialogue for it.

use std::cell::Cell;
use std::rc::Rc;

use gtk4::prelude::*;

use super::questions::closes_on_escape;
use super::{Host, with};

impl Host {
    /// The dialogue [`viewer_host::native_window::NativeWindow::ask_typing_language`] asks for:
    /// the question, an entry holding `question.offered`, the refusal beside it where the last
    /// answer was not a tag, and two answers. Enter in the entry presses the first; Escape and the
    /// close button withdraw the question, and the held save is not made.
    pub(super) fn put_up_the_typing_question(&mut self, question: &viewer_host::typing::Question) {
        use viewer_host::typing::{QUESTION, QUESTION_TITLE, STATE_IT, STATE_NONE};
        let dialog = gtk4::Window::new();
        dialog.set_title(Some(QUESTION_TITLE));
        dialog.set_modal(true);
        dialog.set_transient_for(Some(&self.ui.window));
        dialog.set_default_size(440, -1);
        let column = gtk4::Box::new(gtk4::Orientation::Vertical, 8);
        column.set_margin_top(12);
        column.set_margin_bottom(12);
        column.set_margin_start(12);
        column.set_margin_end(12);
        let words = gtk4::Label::new(Some(QUESTION));
        words.set_wrap(true);
        words.set_xalign(0.0);
        words.set_max_width_chars(60);
        column.append(&words);
        let entry = gtk4::Entry::new();
        entry.set_text(&question.offered);
        entry.update_relation(&[gtk4::accessible::Relation::LabelledBy(
            &[words.upcast_ref()],
        )]);
        column.append(&entry);
        if !question.refused.is_empty() {
            let refused = gtk4::Label::new(Some(&question.refused));
            refused.set_wrap(true);
            refused.set_xalign(0.0);
            refused.add_css_class("error");
            column.append(&refused);
        }
        let answers = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
        answers.set_halign(gtk4::Align::End);
        let none = gtk4::Button::with_label(STATE_NONE);
        let state = gtk4::Button::with_label(STATE_IT);
        state.add_css_class("suggested-action");
        answers.append(&none);
        answers.append(&state);
        column.append(&answers);
        dialog.set_child(Some(&column));

        // Closing the dialogue is an answer of its own — the question withdrawn — so a close
        // that follows a pressed answer must not give it as well.
        let answered = Rc::new(Cell::new(false));
        let answer = {
            let me = self.me.clone();
            let dialogue = dialog.clone();
            let answered = Rc::clone(&answered);
            move |text: String| {
                answered.set(true);
                dialogue.close();
                with(&me, |host| {
                    use viewer_host::native_window::NativeWindow;
                    host.typing_language_answered(&text);
                });
            }
        };
        {
            let answer = answer.clone();
            let entry = entry.clone();
            state.connect_clicked(move |_| answer(entry.text().to_string()));
        }
        {
            let answer = answer.clone();
            none.connect_clicked(move |_| answer(String::new()));
        }
        entry.connect_activate(move |entry| answer(entry.text().to_string()));
        {
            let me = self.me.clone();
            dialog.connect_close_request(move |_| {
                if !answered.get() {
                    with(&me, |host| {
                        use viewer_host::native_window::NativeWindow;
                        host.typing_language_withdrawn();
                    });
                }
                gtk4::glib::Propagation::Proceed
            });
        }
        closes_on_escape(&dialog);
        dialog.present();
        entry.grab_focus();
    }
}
