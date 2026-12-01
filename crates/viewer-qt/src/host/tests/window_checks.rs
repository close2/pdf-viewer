//! The C++ half checked from inside a window on Qt's offscreen platform (review 2392).
//!
//! The rest of this suite drives `Host` with no `QApplication`; these four findings live in
//! `window.cpp`, so the window is built for real and `window_checks` reports what it found there.

use super::{committed, opened};

/// 2392-Q01, Q02, Q05, Q11 and Q12, each a sentence when it fails: a field destroyed while its
/// chooser is open is not written to; a sentence quoting a document is shown as the characters it
/// is; a right or a middle button presses nothing; the toolbar's buttons have names (ADRs
/// 4043–4046); a dropped file opens and a dropped web address is refused by name (ADR 4149).
#[test]
fn the_window_holds_no_dead_field_and_reads_no_document_as_markup() {
    // Canonical, because a file dialogue reads `..` in a selected name as a name of its own.
    let document = committed()
        .canonicalize()
        .expect("the committed document exists");
    let host = opened(&document);
    let failed = crate::bridge::ffi::window_checks(
        Box::new(host),
        document
            .to_str()
            .expect("the committed document's path is UTF-8"),
    );
    assert!(failed.is_empty(), "{failed:#?}");
}

/// 2392-Q02 across the whole window: every label `window.cpp` makes is `plainLabel`'s but the
/// one rich reply thread, and every tooltip it sets is `plainTip`'s (ADR 4044). The offscreen
/// check above reads the status line; this holds the sinks no test can open a dialogue on.
#[test]
fn every_label_and_tooltip_in_the_window_is_plain_text() {
    let window = include_str!("../../../cpp/window.cpp");
    let helper = window
        .find("QLabel* plainLabel(")
        .expect("window.cpp defines plainLabel");
    let helper_end = helper
        + window[helper..]
            .find("\n}\n")
            .expect("plainLabel has a body");
    let mut stray = Vec::new();
    for (at, _) in window.match_indices("new QLabel") {
        let line = window[..at].lines().count();
        let rest = &window[at..];
        let rich_thread = rest.starts_with("new QLabel(text(richThread ? ");
        if !(helper..helper_end).contains(&at) && !rich_thread {
            stray.push(format!("line {line}: a QLabel made outside plainLabel"));
        }
    }
    for (at, _) in window.match_indices("setToolTip(") {
        let line = window[..at].lines().count();
        if !window[at..].starts_with("setToolTip(plainTip(") {
            stray.push(format!("line {line}: a tooltip set without plainTip"));
        }
    }
    assert!(stray.is_empty(), "{stray:#?}");
}

/// 2392-Q06 across the whole window: no entry counts Table 232's `/MaxLen` in UTF-16 units.
/// `QLineEdit::setMaxLength` is that count, and `capInCharacters` is the one cap a one-line or a
/// password entry has (ADR 4128); the offscreen check above holds what the cap does.
#[test]
fn no_entry_counts_max_len_in_utf16_units() {
    let window = include_str!("../../../cpp/window.cpp");
    assert!(
        !window.contains("->setMaxLength(") && !window.contains(".setMaxLength("),
        "window.cpp caps an entry with QLineEdit::setMaxLength, which counts UTF-16 units"
    );
}
