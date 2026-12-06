//! One item of a `Link` or `PossibleValues` group, with the version the model says it appeared in.
//!
//! Arlington writes an item that a later edition of the standard added by wrapping it in a
//! predicate: `fn:SinceVersion(2.0,ActionGoToDp)` in a `Link` cell, and
//! `fn:SinceVersion(2.0,EncryptedPayload)` in a `PossibleValues` cell. The item's own
//! `SinceVersion` column cannot say this, because the column belongs to the *key*, and a key that
//! has existed since PDF 1.2 may still have gained a value in PDF 2.0. So a reader asking "what in
//! this file is past ISO 32000-1" needs the wrapper read, and this module reads it.
//!
//! The rest of the predicate language stays uninterpreted, as the crate comment says it does:
//! a wrapper whose last argument is the item (`fn:Deprecated(2.0,X)`, `fn:Extension(Name,X)`,
//! `fn:IsPDFVersion(1.2,X)`, `fn:RequiredValue(cond,X)`) is stepped through to reach the item,
//! and records only whether the item is reachable without an extension. An item that is an
//! expression rather than a name (`fn:Eval(@TM>0)`) has no [`Item::value`].

use crate::Version;

/// One item of a group, read through the predicates that wrap it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Item<'a> {
    /// The item as the model writes it, predicates and all.
    pub raw: &'a str,
    /// The name or object type the item stands for, where it is one.
    ///
    /// `None` for an expression (`fn:Eval(...)`) or anything else that is not a single token.
    pub value: Option<&'a str>,
    /// The version a `fn:SinceVersion` wrapper states, the latest where two are nested.
    ///
    /// `None` where no wrapper states one: the item is as old as the key it belongs to.
    pub since: Option<Version>,
    /// Whether a `fn:Extension` wrapper makes the item an extension's rather than the standard's.
    pub extension: bool,
}

/// The items of one `Link` or `PossibleValues` group, split at the commas outside every
/// predicate's parentheses.
///
/// ```
/// let items: Vec<_> = pdf_spec::items("A,fn:SinceVersion(2.0,B),fn:Eval(@C>0)").collect();
/// assert_eq!(items[0].value, Some("A"));
/// assert_eq!(items[1].value, Some("B"));
/// assert_eq!(items[1].since, Some(pdf_spec::Version::V2_0));
/// assert_eq!(items[2].value, None);
/// ```
pub fn items(group: &str) -> impl Iterator<Item = Item<'_>> {
    let mut rest = Some(group);
    std::iter::from_fn(move || {
        loop {
            let text = rest?;
            let (item, after) = split_once_outside(text);
            rest = after;
            let item = item.trim();
            if !item.is_empty() {
                return Some(read(item));
            }
        }
    })
}

/// The first item of `text` and what follows its comma, `None` where it was the last.
fn split_once_outside(text: &str) -> (&str, Option<&str>) {
    let mut depth = 0usize;
    for (at, byte) in text.bytes().enumerate() {
        match byte {
            b'(' => depth = depth.saturating_add(1),
            b')' => depth = depth.saturating_sub(1),
            b',' if depth == 0 => {
                return (
                    text.get(..at).unwrap_or(""),
                    text.get(at.saturating_add(1)..),
                );
            }
            _ => {}
        }
    }
    (text, None)
}

/// Reads one item through its wrappers.
fn read(raw: &str) -> Item<'_> {
    let mut since = None;
    let mut extension = false;
    let mut inner = raw;
    while let Some(rest) = inner.strip_prefix("fn:") {
        let Some(open) = rest.find('(') else {
            return Item {
                raw,
                value: None,
                since,
                extension,
            };
        };
        let function = rest.get(..open).unwrap_or("");
        let Some(arguments) = rest
            .get(open.saturating_add(1)..)
            .and_then(|body| body.strip_suffix(')'))
        else {
            break;
        };
        let (first, last) = split_once_outside(arguments);
        let Some(last) = last else {
            // A one-argument predicate (`fn:Eval(...)`) is a condition, not a wrapper.
            return Item {
                raw,
                value: None,
                since,
                extension,
            };
        };
        match function {
            "SinceVersion" => {
                if let Some(version) = version(first.trim()) {
                    since = Some(since.map_or(version, |so_far: Version| so_far.max(version)));
                }
            }
            "Extension" => extension = true,
            _ => {}
        }
        inner = last.trim();
    }
    let value = (!inner.is_empty()
        && inner
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'.' | b'-')))
    .then_some(inner);
    Item {
        raw,
        value,
        since,
        extension,
    }
}

/// A version as the model writes one.
fn version(text: &str) -> Option<Version> {
    Some(match text {
        "1.0" => Version::V1_0,
        "1.1" => Version::V1_1,
        "1.2" => Version::V1_2,
        "1.3" => Version::V1_3,
        "1.4" => Version::V1_4,
        "1.5" => Version::V1_5,
        "1.6" => Version::V1_6,
        "1.7" => Version::V1_7,
        "2.0" => Version::V2_0,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::{Version, items};

    #[test]
    fn a_nested_wrapper_keeps_its_version_and_its_extension() {
        let found: Vec<_> =
            items("U3D,PRC,fn:SinceVersion(2.0,fn:Extension(ISO_TS_24064,STEP))").collect();
        assert_eq!(found.len(), 3);
        let step = found[2];
        assert_eq!(step.value, Some("STEP"));
        assert_eq!(step.since, Some(Version::V2_0));
        assert!(step.extension);
    }

    #[test]
    fn a_condition_and_a_required_value_are_read_as_what_they_are() {
        let found: Vec<_> =
            items("fn:RequiredValue((@V==2) || (@V==3),3),fn:Eval(@P>=0)").collect();
        assert_eq!(found[0].value, Some("3"));
        assert_eq!(found[0].since, None);
        assert_eq!(found[1].value, None);
    }

    #[test]
    fn a_version_a_dotted_name_and_an_empty_group() {
        let found: Vec<_> = items("1.7, 2.0").collect();
        assert_eq!(found[1].value, Some("2.0"));
        assert_eq!(items("").count(), 0);
    }
}
