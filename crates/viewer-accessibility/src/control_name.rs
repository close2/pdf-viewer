//! The name a host hands an assistive technology for a form field's control (ADR 4926).
//!
//! ISO 32000-2 §14.9.3:
//!
//! > An alternative name may be specified for an interactive form field (see 12.7, "Forms")
//! > which, if present, shall be used in place of the actual field name when an interactive PDF
//! > processor identifies the field in a user-interface.
//!
//! An assistive technology is such an interface, and it reads every control's name, not only the
//! one a person rests the pointer on: so each host sets it on every control it places while one is
//! listening. A field's qualified name joins every ancestor's partial name (§12.7.4.2), and written
//! whole for every control of review 2496's B01 chain (4096 fields, each `/T` one 64 KiB string)
//! that is about 512 GiB. The name spoken is therefore bounded, and made without writing out more
//! of the field's name than it keeps (`pdf_model::view::FieldName::shown_within`).

use pdf_model::view::FieldName;

/// The most bytes of a field's name a control's accessible name holds, before Table 227 bit 2's
/// word: a choice, since §14.9.3 states no length. A kibibyte is several sentences of speech, far
/// past any name a person identifies a field by, and 4096 controls of it are 4 MiB.
pub const NAME_BYTES: usize = 1024;

/// §14.9.3's name of a control's field in at most [`NAME_BYTES`] bytes, and Table 227 bit 2
/// beside it: what a host sets as the accessible name or description of the control.
#[must_use]
pub fn control_name(name: &FieldName, required: bool) -> String {
    let shown = name.shown_within(NAME_BYTES);
    if required {
        return format!("{shown} (required)");
    }
    shown.into_owned()
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use pdf_model::view::QualifiedName;

    use super::*;

    /// A short name is spoken whole, and a required field says so after it.
    #[test]
    fn a_short_name_is_spoken_whole() {
        let name = FieldName {
            qualified: QualifiedName::root("form").child("total"),
            alternative: None,
        };
        assert_eq!(control_name(&name, false), "form.total");
        assert_eq!(control_name(&name, true), "form.total (required)");
    }

    /// The deepest field of B01's chain is spoken in a kibibyte: its own partial name's beginning.
    #[test]
    fn the_deepest_name_of_the_chain_is_spoken_within_the_bound() {
        let partial: Arc<str> = Arc::from("a".repeat(64 << 10));
        let deep = (1..4096).fold(QualifiedName::root(Arc::clone(&partial)), |name, _| {
            name.child(Arc::clone(&partial))
        });
        let name = FieldName {
            qualified: deep,
            alternative: None,
        };
        assert_eq!(control_name(&name, false).len(), NAME_BYTES);
    }
}
