//! The classes of repair this crate's readers make, on `pdf_syntax`'s one channel (ADR 3477,
//! ADR 6397).
//!
//! # Why this crate declares its own
//!
//! This crate reads document objects through the [`pdf_syntax::Document`] it is handed — shading
//! dictionaries, functions, colour spaces, ICC profiles, transfer and black-generation functions —
//! at a level `pdf_syntax` cannot name, and its bounds are on the same channel already
//! (`bound_classes!` in [`crate::function`] and [`crate::icc`], ADR 4393). So it is one of the
//! reader crates of ADR 3477: its classes are declared here, in the `colour/` family its bounds
//! carry, and listed in [`CLASSES`], so a validator maps every class by its stable name.
//!
//! # Who records a class
//!
//! A reader of this crate that repairs an object it reads on its own account — a shading's
//! dictionary — records the class on the document it was handed, at that object, where it makes
//! the repair: the viewer, the validator and the print path all build shadings, and a class only
//! some of them recorded would be a repair the log hears of by accident (the argument of
//! `pdf_font::repair`, ADR 3565). A reader that parses one entry for a caller that owns the
//! dictionary — [`crate::shading::matrix_of`], which reads a pattern's `/Matrix` for
//! `pdf_model`'s interpreter — returns a typed refusal instead, and the caller records its own
//! class at its own site, as `pdf_syntax`'s lexer hands its repairs to whoever placed the bytes.
//!
//! What is **not** a class is said beside the code, with a `// not a repair:` comment naming the
//! clause that makes the reading the specification's own.

use pdf_syntax::RepairClass;

macro_rules! classes {
    ($($(#[$doc:meta])* $item:ident = $name:literal, $clause:literal, $instead:literal;)*) => {
        $(
            $(#[$doc])*
            pub static $item: RepairClass = RepairClass {
                name: $name,
                clause: $clause,
                read_instead: $instead,
            };
        )*
        /// Every class this crate records, in declaration order (ADR 3477).
        pub static CLASSES: &[&RepairClass] = &[$(&$item),*];
    };
}

classes! {
    /// A type 1 shading's `/Matrix` that is present and is not an array of six numbers.
    SHADING_MATRIX_MALFORMED = "colour/shading-matrix-malformed", "ISO 32000-2 §8.7.4.5.2",
        "a function-based shading's /Matrix that is not an array of six numbers was read as the \
         identity, the entry's default";
}

#[cfg(test)]
mod tests {
    use super::CLASSES;

    /// Every name is this crate's, unique, and every clause is ISO 32000-2's.
    #[test]
    fn every_class_is_named_once_under_this_crate() {
        let mut names = std::collections::BTreeSet::new();
        for class in CLASSES {
            assert!(class.name.starts_with("colour/"), "{}", class.name);
            assert!(
                class.clause.starts_with("ISO 32000-2 \u{a7}"),
                "{}",
                class.name
            );
            assert!(names.insert(class.name), "{} twice", class.name);
        }
    }
}
