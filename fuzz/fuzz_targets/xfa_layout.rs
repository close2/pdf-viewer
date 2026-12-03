//! Fuzzes XFA 3.3's positioned layout over one XDP document's bytes: the template's sizes,
//! anchors, margins and presence and the merge's instances are the document's, unchecked, and the
//! layout places each on the first page (`xfa_form::layout`, ADR 4278; review 2489-Z01).
//!
//! **It never panics, and the layout stays inside its budget**: a layout either refuses with a
//! typed error or places at most `MAX_LAYOUT_NODES` nodes, every node's parent before it on its
//! page. The host's metrics are a fixed-pitch face, so the text a draw or a field holds is measured
//! without a font program.

#![no_main]

use libfuzzer_sys::fuzz_target;
use xfa_form::layout::{LineMetrics, MAX_LAYOUT_NODES, TextMetrics, lay_out};
use xfa_form::locale::LocaleSet;
use xfa_form::merge::FormDom;
use xfa_form::template::{Font, Template};
use xfa_form::xml;

/// Every character advances half the font's size; a line reaches 0.8 of it up and 0.2 down.
struct Pitch;

impl TextMetrics for Pitch {
    fn advance(&self, font: &Font, text: &str) -> f64 {
        text.chars().fold(0.0, |n, _| n + 1.0) * font.size / 2.0
    }

    fn line(&self, font: &Font) -> LineMetrics {
        LineMetrics {
            ascent: 0.8 * font.size,
            descent: 0.2 * font.size,
        }
    }
}

fuzz_target!(|input: &[u8]| {
    let Ok(form) = FormDom::from_xdp(input) else {
        return;
    };
    // The template `from_xdp` merged: the root's `template` child, else the first anywhere.
    let Ok(tree) = xml::parse(input) else {
        return;
    };
    let Some(root) = tree.child(0, "template").or_else(|| tree.first("template")) else {
        return;
    };
    let template = Template::read(&tree, root);
    if let Ok(layout) = lay_out(&template, &form, &LocaleSet::default(), &Pitch) {
        let placed: usize = layout.pages.iter().map(|page| page.nodes.len()).sum();
        assert!(placed <= MAX_LAYOUT_NODES);
        for page in &layout.pages {
            for (at, node) in page.nodes.iter().enumerate() {
                assert!(node.parent.is_none_or(|parent| parent < at));
            }
        }
    }
});
