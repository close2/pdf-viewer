//! A queue's input bins, read from its `PrintCapabilities`, so that a person can name one (RFC
//! 0017 section 4.2's `--tray NAME`, ADR 4949).
//!
//! No clause of ISO 32000-2 names a printer's trays: §12.2 Table 147's `/PickTrayByPDFSize` is the
//! one entry about a tray, and it chooses by size rather than by name. The names are the
//! printer's, and Windows states them in the queue's `PrintCapabilities` document, Microsoft's
//! Print Schema (<https://learn.microsoft.com/en-us/windows/win32/printdocs/printschema>). Its
//! framework puts every setting a printer offers in a `psf:Feature` whose `name` is a qualified
//! name, each choice in a `psf:Option` of its own whose `name` is one too, and a human-readable
//! label in a `psf:Property` named `psk:DisplayName`. Three of its keywords hold the input bin —
//! `psk:JobInputBin`, `psk:DocumentInputBin` and `psk:PageInputBin` — of which the keyword pages
//! say "Both should not be specified simultaneously", and the options the schema itself names
//! (`psk:AutoSelect`, `psk:Manual`, `psk:Cassette`, `psk:Tractor`, `psk:AutoSheetFeeder`) sit
//! beside a driver's own, in a namespace the driver declares ("Tray 2" as `ns0000:Tray2`, say).
//!
//! What this module reads is that much and no more: each named option of the three bin features,
//! its namespace, its local name, and its display name. An option a driver wrote without a `name`
//! is selected in a ticket only by restating its scored properties, which no ticket this tree
//! writes does, so it is not offered.

use std::fmt;

use crate::ticket::KEYWORDS;

/// The Print Schema framework's namespace, which `psf:Feature`, `psf:Option`, `psf:Property` and
/// `psf:Value` are in.
pub(crate) const FRAMEWORK: &str =
    "http://schemas.microsoft.com/windows/2003/08/printing/printschemaframework";

/// The most elements a capabilities document may hold: a queue's whole document is some hundreds
/// of features, each of some tens of elements, so this is two orders of magnitude past any.
const MOST_ELEMENTS: usize = 1 << 20;

/// The deepest nesting a capabilities document may hold: the framework nests a value five deep
/// (`PrintCapabilities`, `Feature`, `Option`, `ScoredProperty`, `Value`), and a sub-feature adds a
/// level each time.
const DEEPEST: usize = 64;

/// Which of the Print Schema's three input-bin features offers a bin.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum BinFeature {
    /// `psk:JobInputBin`: the bin for the whole job.
    Job,
    /// `psk:DocumentInputBin`: the bin for one document of the job.
    Document,
    /// `psk:PageInputBin`: the bin for one page; a job-level ticket states it for every page, since
    /// the framework's "per page settings in a Page Level ticket override the identical per page
    /// settings in a Document or Job Level ticket" makes a job-level page setting each page's
    /// default.
    Page,
}

impl BinFeature {
    /// The feature's Print Schema keyword, in the `psk:` prefix every ticket this tree writes
    /// declares.
    #[must_use]
    pub fn keyword(self) -> &'static str {
        match self {
            Self::Job => "psk:JobInputBin",
            Self::Document => "psk:DocumentInputBin",
            Self::Page => "psk:PageInputBin",
        }
    }

    fn from_local(local: &str) -> Option<Self> {
        match local {
            "JobInputBin" => Some(Self::Job),
            "DocumentInputBin" => Some(Self::Document),
            "PageInputBin" => Some(Self::Page),
            _ => None,
        }
    }
}

/// One input bin a queue offers: an option of one of the three bin features.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InputBin {
    /// The feature that offers it.
    pub feature: BinFeature,
    /// The namespace its option's name is in: the Print Schema keywords' for the five the schema
    /// names, a driver's own for the rest.
    pub namespace: String,
    /// The option's local name (`Tray2`).
    pub name: String,
    /// The option's name as the capabilities document wrote it, prefix and all (`ns0000:Tray2`),
    /// which is how a person may also name it.
    pub written: String,
    /// The option's `psk:DisplayName`, where it states one (`Tray 2`).
    pub display_name: Option<String>,
}

impl InputBin {
    /// Whether the bin is one of the schema's own options, with local name `keyword`.
    #[must_use]
    pub fn is_keyword(&self, keyword: &str) -> bool {
        self.namespace == KEYWORDS && self.name == keyword
    }

    /// Whether `asked` names this bin: its display name, its local name, or its name as written,
    /// each without regard to case, since a person types a tray's label and not its spelling.
    fn answers(&self, asked: &str) -> bool {
        let same = |name: &str| name.trim().to_lowercase() == asked.trim().to_lowercase();
        self.display_name.as_deref().is_some_and(same) || same(&self.name) || same(&self.written)
    }
}

impl fmt::Display for InputBin {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.display_name {
            Some(display) => write!(f, "\"{display}\" ({})", self.written),
            None => write!(f, "{}", self.written),
        }
    }
}

/// Why a capabilities document was not read.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum CapabilitiesError {
    /// Not well-formed XML, or past the reader's limits.
    #[error("the queue's PrintCapabilities is not XML this reader takes: {0}")]
    Malformed(String),
    /// A qualified name whose prefix no declaration in scope binds.
    #[error("the queue's PrintCapabilities uses the undeclared prefix {0:?}")]
    Undeclared(String),
    /// Well-formed, but its root is not the framework's `PrintCapabilities`.
    #[error("the queue's answer is not a Print Schema PrintCapabilities document")]
    NotCapabilities,
}

/// Why no bin was chosen for a name a person gave.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NotChosen {
    /// No bin the queue offers answers to the name.
    NotOffered {
        /// The name asked for.
        asked: String,
        /// Every bin the queue offers, as [`InputBin`] displays it.
        offered: Vec<String>,
    },
    /// More than one of one feature's bins answers to it.
    Ambiguous {
        /// The name asked for.
        asked: String,
        /// The bins that answer, as [`InputBin`] displays them.
        answering: Vec<String>,
    },
}

impl fmt::Display for NotChosen {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotOffered { asked, offered } if offered.is_empty() => write!(
                f,
                "the printer offers no tray named \"{asked}\": its PrintCapabilities names no \
                 input bin"
            ),
            Self::NotOffered { asked, offered } => write!(
                f,
                "the printer offers no tray named \"{asked}\"; it offers {}",
                offered.join(", ")
            ),
            Self::Ambiguous { asked, answering } => write!(
                f,
                "\"{asked}\" names more than one of the printer's trays: {}",
                answering.join(", ")
            ),
        }
    }
}

impl std::error::Error for NotChosen {}

/// Every named option of the three input-bin features in `document`, a Print Schema
/// `PrintCapabilities`, ordered job, document, then page, and within each as the document lists
/// them.
///
/// # Errors
///
/// [`CapabilitiesError`] where the document is not well-formed, binds no namespace to a prefix it
/// uses in a name, or is not a `PrintCapabilities`.
pub fn input_bins(document: &str) -> Result<Vec<InputBin>, CapabilitiesError> {
    let root = tree(document)?;
    if root.name != (FRAMEWORK.to_owned(), "PrintCapabilities".to_owned()) {
        return Err(CapabilitiesError::NotCapabilities);
    }
    let mut bins = Vec::new();
    for feature in root.children_named("Feature") {
        let Some(feature_kind) = feature
            .name_attribute
            .as_ref()
            .filter(|name| name.namespace == KEYWORDS)
            .and_then(|name| BinFeature::from_local(&name.local))
        else {
            continue;
        };
        for option in feature.children_named("Option") {
            let Some(name) = &option.name_attribute else {
                continue;
            };
            bins.push(InputBin {
                feature: feature_kind,
                namespace: name.namespace.clone(),
                name: name.local.clone(),
                written: name.written.clone(),
                display_name: option.display_name(),
            });
        }
    }
    // Stable, so each feature keeps the document's order.
    bins.sort_by_key(|bin| bin.feature);
    Ok(bins)
}

/// The bin `asked` names among `bins`: from the first feature, in [`input_bins`]' order, that has
/// one answering to it — the job's before a page's, so that a ticket states one bin feature and
/// not two, as the keyword pages ask.
///
/// # Errors
///
/// [`NotChosen::NotOffered`] naming every bin offered, where none answers; [`NotChosen::Ambiguous`]
/// where two options of one feature do.
pub fn choose<'a>(bins: &'a [InputBin], asked: &str) -> Result<&'a InputBin, NotChosen> {
    let Some(first) = bins.iter().find(|bin| bin.answers(asked)) else {
        return Err(NotChosen::NotOffered {
            asked: asked.to_owned(),
            offered: offered(bins),
        });
    };
    let answering: Vec<&InputBin> = bins
        .iter()
        .filter(|bin| bin.feature == first.feature && bin.answers(asked))
        .collect();
    if answering.len() > 1 {
        return Err(NotChosen::Ambiguous {
            asked: asked.to_owned(),
            answering: answering.iter().map(ToString::to_string).collect(),
        });
    }
    Ok(first)
}

/// The bin a schema keyword names (`Cassette`), from the first feature that offers it.
#[must_use]
pub fn keyword_bin<'a>(bins: &'a [InputBin], keyword: &str) -> Option<&'a InputBin> {
    bins.iter().find(|bin| bin.is_keyword(keyword))
}

/// Every bin, each once, as a refusal lists them: an option two features both offer is one tray.
#[must_use]
pub fn offered(bins: &[InputBin]) -> Vec<String> {
    let mut seen: Vec<(&str, &str)> = Vec::new();
    let mut out = Vec::new();
    for bin in bins {
        let key = (bin.namespace.as_str(), bin.name.as_str());
        if !seen.contains(&key) {
            seen.push(key);
            out.push(bin.to_string());
        }
    }
    out
}

/// A qualified name resolved against the declarations in scope.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Resolved {
    namespace: String,
    local: String,
    written: String,
}

/// One element of the document: its resolved name, its `name` attribute resolved as the qualified
/// name the framework makes it, its character data, and its children.
#[derive(Debug)]
struct Node {
    name: (String, String),
    name_attribute: Option<Resolved>,
    text: String,
    children: Vec<Node>,
}

impl Node {
    fn children_named<'a>(&'a self, local: &'a str) -> impl Iterator<Item = &'a Node> + 'a {
        self.children
            .iter()
            .filter(move |child| child.name.0 == FRAMEWORK && child.name.1 == local)
    }

    /// The `psk:DisplayName` property's value, trimmed, where it holds any text.
    fn display_name(&self) -> Option<String> {
        self.children_named("Property")
            .find(|property| {
                property
                    .name_attribute
                    .as_ref()
                    .is_some_and(|name| name.namespace == KEYWORDS && name.local == "DisplayName")
            })
            .and_then(|property| property.children_named("Value").next())
            .map(|value| value.text.trim().to_owned())
            .filter(|text| !text.is_empty())
    }
}

/// An element begun but not yet closed: its name as written, its attributes, and the namespace
/// declarations it makes.
struct Open {
    prefix: String,
    local: String,
    name: Option<String>,
    declared: Vec<(String, String)>,
    node: Option<Node>,
}

/// The document as a tree of [`Node`]s, each name resolved by XML Namespaces' scoping.
fn tree(document: &str) -> Result<Node, CapabilitiesError> {
    let malformed = |why: String| CapabilitiesError::Malformed(why);
    let mut stack: Vec<Open> = Vec::new();
    let mut root = None;
    let mut elements = 0_usize;
    for token in xmlparser::Tokenizer::from(document) {
        let token = token.map_err(|error| malformed(error.to_string()))?;
        match token {
            xmlparser::Token::ElementStart { prefix, local, .. } => {
                elements = elements.saturating_add(1);
                if elements > MOST_ELEMENTS || stack.len() >= DEEPEST {
                    return Err(malformed("past the reader's limits".to_owned()));
                }
                stack.push(Open {
                    prefix: prefix.as_str().to_owned(),
                    local: local.as_str().to_owned(),
                    name: None,
                    declared: Vec::new(),
                    node: None,
                });
            }
            xmlparser::Token::Attribute {
                prefix,
                local,
                value,
                ..
            } => {
                let value = crate::xps::markup::unescape(value.as_str())
                    .ok_or_else(|| malformed("an entity reference".to_owned()))?;
                let open = stack
                    .last_mut()
                    .ok_or_else(|| malformed("an attribute outside an element".to_owned()))?;
                match (prefix.as_str(), local.as_str()) {
                    ("xmlns", declared) => open.declared.push((declared.to_owned(), value)),
                    ("", "xmlns") => open.declared.push((String::new(), value)),
                    ("", "name") => open.name = Some(value),
                    _ => {}
                }
            }
            xmlparser::Token::ElementEnd { end, .. } => match end {
                xmlparser::ElementEnd::Open => begin(&mut stack)?,
                xmlparser::ElementEnd::Empty => {
                    begin(&mut stack)?;
                    close(&mut stack, &mut root)?;
                }
                xmlparser::ElementEnd::Close(..) => close(&mut stack, &mut root)?,
            },
            xmlparser::Token::Text { text } => {
                if let Some(node) = stack.last_mut().and_then(|open| open.node.as_mut()) {
                    let text = crate::xps::markup::unescape(text.as_str())
                        .ok_or_else(|| malformed("an entity reference".to_owned()))?;
                    node.text.push_str(&text);
                }
            }
            xmlparser::Token::Cdata { text, .. } => {
                if let Some(node) = stack.last_mut().and_then(|open| open.node.as_mut()) {
                    node.text.push_str(text.as_str());
                }
            }
            _ => {}
        }
    }
    root.ok_or_else(|| malformed("no root element".to_owned()))
}

/// The element on top of `stack` resolved, once its attributes are all read.
fn begin(stack: &mut [Open]) -> Result<(), CapabilitiesError> {
    let (open, outer) = stack
        .split_last_mut()
        .ok_or_else(|| CapabilitiesError::Malformed("an end before a start".to_owned()))?;
    let scope = |prefix: &str| -> Option<String> {
        std::iter::once(&*open)
            .chain(outer.iter().rev())
            .find_map(|element| {
                element
                    .declared
                    .iter()
                    .find(|(declared, _)| declared == prefix)
                    .map(|(_, namespace)| namespace.clone())
            })
    };
    let namespace = scope(&open.prefix).unwrap_or_default();
    let name_attribute = match &open.name {
        Some(written) => {
            let (prefix, local) = written.split_once(':').unwrap_or(("", written.as_str()));
            let namespace =
                scope(prefix).ok_or_else(|| CapabilitiesError::Undeclared(prefix.to_owned()))?;
            Some(Resolved {
                namespace,
                local: local.to_owned(),
                written: written.clone(),
            })
        }
        None => None,
    };
    open.node = Some(Node {
        name: (namespace, open.local.clone()),
        name_attribute,
        text: String::new(),
        children: Vec::new(),
    });
    Ok(())
}

/// The element on top of `stack` closed into its parent, or into `root` where it is outermost.
fn close(stack: &mut Vec<Open>, root: &mut Option<Node>) -> Result<(), CapabilitiesError> {
    let node = stack
        .pop()
        .and_then(|open| open.node)
        .ok_or_else(|| CapabilitiesError::Malformed("an unbalanced end tag".to_owned()))?;
    match stack.last_mut().and_then(|open| open.node.as_mut()) {
        Some(parent) => parent.children.push(node),
        None if root.is_none() => *root = Some(node),
        None => return Err(CapabilitiesError::Malformed("two root elements".to_owned())),
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A `PrintCapabilities` in the form the Print Schema's framework page gives one
    /// (learn.microsoft.com, `printdocs/printschema`, its `PrintCapabilities` document): the root in
    /// the framework's namespace with the keywords' bound to `psk`, a `psf:Feature` per setting
    /// carrying its `psf:SelectionType` and `psk:DisplayName` properties, and a `psf:Option` per
    /// choice with a `psk:DisplayName` of its own. The `JobInputBin` keyword page's options are
    /// `psk:AutoSelect` and `psk:Manual`; `ns0000:Tray2` is a driver's own option in its own
    /// namespace, as the framework's private-keyword rule has it, and `PageInputBin` offers one of
    /// the schema's again, as a driver that offers both features does.
    const SAMPLE: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<psf:PrintCapabilities xmlns:psf="http://schemas.microsoft.com/windows/2003/08/printing/printschemaframework"
    xmlns:psk="http://schemas.microsoft.com/windows/2003/08/printing/printschemakeywords"
    xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance"
    xmlns:xsd="http://www.w3.org/2001/XMLSchema"
    xmlns:ns0000="http://schemas.example.com/printing/contoso" version="1">
  <psf:Feature name="psk:JobCollateAllDocuments">
    <psf:Option name="psk:Collated"/>
  </psf:Feature>
  <psf:Feature name="psk:JobInputBin">
    <psf:Property name="psf:SelectionType">
      <psf:Value xsi:type="xsd:QName">psk:PickOne</psf:Value>
    </psf:Property>
    <psf:Property name="psk:DisplayName">
      <psf:Value xsi:type="xsd:string">Paper Source</psf:Value>
    </psf:Property>
    <psf:Option name="psk:AutoSelect" constrained="psk:None">
      <psf:Property name="psk:DisplayName">
        <psf:Value xsi:type="xsd:string">Automatically Select</psf:Value>
      </psf:Property>
    </psf:Option>
    <psf:Option name="psk:Manual">
      <psf:Property name="psk:DisplayName">
        <psf:Value xsi:type="xsd:string">Manual Feed</psf:Value>
      </psf:Property>
    </psf:Option>
    <psf:Option name="ns0000:Tray2">
      <psf:Property name="psk:DisplayName">
        <psf:Value xsi:type="xsd:string">Tray 2 &amp; Envelopes</psf:Value>
      </psf:Property>
      <psf:ScoredProperty name="psk:BinType">
        <psf:Value xsi:type="xsd:QName">psk:Cassette</psf:Value>
      </psf:ScoredProperty>
    </psf:Option>
    <psf:Option>
      <psf:ScoredProperty name="psk:FeedType">
        <psf:Value xsi:type="xsd:QName">psk:Manual</psf:Value>
      </psf:ScoredProperty>
    </psf:Option>
  </psf:Feature>
  <psf:Feature name="psk:PageInputBin">
    <psf:Option name="psk:Cassette"/>
  </psf:Feature>
</psf:PrintCapabilities>"#;

    #[test]
    fn each_named_option_of_an_input_bin_feature_is_a_bin() {
        let bins = input_bins(SAMPLE).expect("the sample reads");
        let read: Vec<(BinFeature, &str, Option<&str>)> = bins
            .iter()
            .map(|bin| {
                (
                    bin.feature,
                    bin.written.as_str(),
                    bin.display_name.as_deref(),
                )
            })
            .collect();
        assert_eq!(
            read,
            [
                (
                    BinFeature::Job,
                    "psk:AutoSelect",
                    Some("Automatically Select")
                ),
                (BinFeature::Job, "psk:Manual", Some("Manual Feed")),
                (BinFeature::Job, "ns0000:Tray2", Some("Tray 2 & Envelopes")),
                (BinFeature::Page, "psk:Cassette", None),
            ]
        );
        assert_eq!(
            bins[2].namespace,
            "http://schemas.example.com/printing/contoso"
        );
        assert_eq!(bins[2].name, "Tray2");
        assert!(bins[1].is_keyword("Manual"));
    }

    #[test]
    fn a_bin_answers_to_its_label_its_name_or_its_name_as_written() {
        let bins = input_bins(SAMPLE).expect("the sample reads");
        for asked in ["tray 2 & envelopes", "Tray2", "ns0000:tray2"] {
            assert_eq!(
                choose(&bins, asked).map(|bin| bin.name.as_str()),
                Ok("Tray2")
            );
        }
        assert_eq!(
            choose(&bins, "Cassette").map(|bin| bin.feature),
            Ok(BinFeature::Page)
        );
        assert_eq!(
            keyword_bin(&bins, "Cassette").map(|bin| bin.feature),
            Some(BinFeature::Page)
        );
    }

    #[test]
    fn an_unknown_name_is_refused_naming_every_bin_offered() {
        let bins = input_bins(SAMPLE).expect("the sample reads");
        let refused = choose(&bins, "Tray 9").expect_err("no such bin");
        assert_eq!(
            refused.to_string(),
            "the printer offers no tray named \"Tray 9\"; it offers \"Automatically Select\" \
             (psk:AutoSelect), \"Manual Feed\" (psk:Manual), \"Tray 2 & Envelopes\" \
             (ns0000:Tray2), psk:Cassette"
        );
        let none = choose(&[], "Tray 2").expect_err("no bins at all");
        assert!(none.to_string().ends_with("names no input bin"), "{none}");
    }

    #[test]
    fn a_name_two_options_of_one_feature_answer_to_is_refused() {
        let doubled = SAMPLE.replace("Manual Feed", "Tray2");
        let bins = input_bins(&doubled).expect("the sample reads");
        assert!(matches!(
            choose(&bins, "tray2"),
            Err(NotChosen::Ambiguous { answering, .. }) if answering.len() == 2
        ));
    }

    #[test]
    fn a_document_that_is_not_capabilities_or_binds_no_prefix_is_refused() {
        assert_eq!(
            input_bins(
                "<psf:PrintTicket xmlns:psf=\"http://schemas.microsoft.com/windows/2003/08/\
                 printing/printschemaframework\"/>"
            ),
            Err(CapabilitiesError::NotCapabilities)
        );
        let unbound = SAMPLE.replace(
            " xmlns:ns0000=\"http://schemas.example.com/printing/contoso\"",
            "",
        );
        assert_eq!(
            input_bins(&unbound),
            Err(CapabilitiesError::Undeclared("ns0000".to_owned()))
        );
        assert!(matches!(
            input_bins("<a><b></a>"),
            Err(CapabilitiesError::Malformed(_))
        ));
    }
}
