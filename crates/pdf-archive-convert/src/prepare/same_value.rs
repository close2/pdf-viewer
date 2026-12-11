//! A metadata value written outside its type's spelling, restated where the spelling names one of
//! that type's values and nothing else (ISO 19005-2 section 6.6.2.3.1; ADR 6077).
//!
//! The XMP Specification gives an `Integer` the spelling of a decimal integer with an optional
//! sign, and a `Boolean` the two words `True` and `False`. Two spellings outside those name one of
//! the type's values without doubt:
//!
//! - **a decimal numeral whose fraction is all zeros** (`8.0`, `+2.0`, `-150.00`) names an integer,
//!   the same integer the numeral without its fraction names, so writing it without the fraction
//!   states the same number;
//! - **one of the two words in other letter case** (`false`, `FALSE`, `true`) names the value the
//!   word does, because the type has two values whose names differ in more than case: ADR 4813's
//!   argument for a closed choice, here applied to the type that has the fewest.
//!
//! An item of an array whose schema gives its items one of the two types is offered the same
//! restatement, because each item is a value of that type (ADR 6374).
//!
//! Each is restated only where the property's schema gives it that type, which the caller checks by
//! reading the packet back: the restatement is offered to every simple value of a misused property
//! and kept only where the property is inside its schema afterwards.
//!
//! **Not restated, and why.** A numeral with a non-zero fraction (`2.3`) names no integer. A
//! quotient (`256/1`) is the notation of the specification's `Rational`, which `TechNote 0010` A020
//! judges as any string: reading it as a number applies a type the property does not have, through
//! a notation no held clause fixes. Anything else (`value: 3`, `Pos - 1`) is text. Each of these
//! keeps the removal, whose loss the report names.

/// The same integer or truth value as `text`, in the spelling the XMP Specification's `Integer` or
/// `Boolean` gives it, where `text` is outside that spelling and names exactly one such value;
/// nothing otherwise.
///
/// The whitespace around the value is the producer's and crosses unchanged.
pub(super) fn in_its_types_spelling(text: &str) -> Option<String> {
    let value = text.trim();
    let restated = integer_without_its_zero_fraction(value).or_else(|| truth_value(value))?;
    let from_value = text.trim_start();
    let before = text.strip_suffix(from_value)?;
    let after = from_value.strip_prefix(value)?;
    Some(format!("{before}{restated}{after}"))
}

/// `D:20221116191452+01'00` as the same instant in ISO 8601: a date written in ISO 32000-2
/// §7.9.4's grammar where the schema defines an XMP `Date`. The clause's `D:` prefix names the
/// grammar and the clause states the default of every field it leaves out, so the text names one
/// instant, which `pdf_model::xmp::spelled_date` writes as the information dictionary's dates are
/// written (ADR 6341). Text after `D:` that the grammar does not read is not offered.
pub(super) fn date_in_the_pdf_grammar(text: &str) -> Option<String> {
    let value = text.trim();
    let date = pdf_syntax::Date::parse(value)?;
    let restated = pdf_model::xmp::spelled_date(&date);
    let from_value = text.trim_start();
    let before = text.strip_suffix(from_value)?;
    let after = from_value.strip_prefix(value)?;
    Some(format!("{before}{restated}{after}"))
}

/// `8.0` as `8`: a signed decimal numeral with digits on both sides of one point and only zeros
/// after it, without the point and the zeros; the sign is the producer's and stays.
fn integer_without_its_zero_fraction(value: &str) -> Option<String> {
    let (whole, fraction) = value.split_once('.')?;
    let digits = whole.strip_prefix(['+', '-']).unwrap_or(whole);
    let decimal = |part: &str| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit());
    (decimal(digits) && decimal(fraction) && fraction.bytes().all(|byte| byte == b'0'))
        .then(|| whole.to_owned())
}

/// `false` as `False`: one of the two words in other letter case, as the word itself; nothing for
/// the words as the specification spells them, which need no restatement.
fn truth_value(value: &str) -> Option<String> {
    ["True", "False"]
        .into_iter()
        .find(|word| value.eq_ignore_ascii_case(word) && value != *word)
        .map(str::to_owned)
}

#[cfg(test)]
mod tests {
    use super::{date_in_the_pdf_grammar, in_its_types_spelling};

    #[test]
    fn a_date_in_the_pdf_grammar_is_written_as_the_same_instant_and_nothing_else_is() {
        let written = date_in_the_pdf_grammar(" D:20221116191452+01'00\n").expect("§7.9.4's date");
        assert!(written.starts_with(" 2022-11-16T19:14:52"), "{written}");
        assert!(
            written.ends_with('\n') && !written.contains("D:"),
            "{written}"
        );
        for text in ["D:2022-11-16", "2022-11-16T19:14:52", "D:", "Date: D:2022"] {
            assert_eq!(date_in_the_pdf_grammar(text), None, "{text}");
        }
    }

    #[test]
    fn a_numeral_whose_fraction_is_zero_is_written_as_its_integer() {
        assert_eq!(in_its_types_spelling("8.0").as_deref(), Some("8"));
        assert_eq!(in_its_types_spelling("+2.0").as_deref(), Some("+2"));
        assert_eq!(in_its_types_spelling("-150.00").as_deref(), Some("-150"));
        assert_eq!(
            in_its_types_spelling(" 48000.0\n").as_deref(),
            Some(" 48000\n")
        );
    }

    #[test]
    fn a_numeral_naming_no_integer_and_a_quotient_are_left() {
        for left in [
            "2.3", "0.5", "4989.5", "256/1", "8.", ".0", "8.0.0", "value: 3", "8",
        ] {
            assert_eq!(in_its_types_spelling(left), None, "{left}");
        }
    }

    #[test]
    fn a_truth_value_in_other_letter_case_is_written_as_the_specification_spells_it() {
        assert_eq!(in_its_types_spelling("false").as_deref(), Some("False"));
        assert_eq!(in_its_types_spelling("FALSE").as_deref(), Some("False"));
        assert_eq!(in_its_types_spelling("true").as_deref(), Some("True"));
        for left in ["True", "False", "yes", "0", "falsey"] {
            assert_eq!(in_its_types_spelling(left), None, "{left}");
        }
    }
}
