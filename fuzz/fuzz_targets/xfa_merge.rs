//! Fuzzes XFA 3.3's merge from one XDP document's bytes: the template and the data are the
//! document's, unchecked, and `occur` multiplies what they state (ADR 3917).
//!
//! **It never panics, and the Form DOM stays inside its budget**: a merge either refuses with a
//! typed error or returns at most `MAX_FORM_NODES` nodes, at least the root, and no more bound
//! nodes than nodes.

#![no_main]

use libfuzzer_sys::fuzz_target;
use pdf_model::xfa::{FormDom, MAX_FORM_NODES};

fuzz_target!(|input: &[u8]| {
    if let Ok(form) = FormDom::from_xdp(input) {
        assert!(form.len() <= MAX_FORM_NODES);
        assert!(!form.is_empty(), "the root is always made");
        assert!(form.bound() <= form.len());
    }
});
