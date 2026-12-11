//! What a redaction does to the XFA resource: the value of every field whose widget it removed is
//! taken out of the packets that hold it, or the resource goes whole (ISO 32000-2 §12.5.6.23,
//! §K.2; ADR 3789).
//!
//! A redaction that removes a field's widget removes the field's `/V`, `/RV` and `/DV` with it,
//! because the widget drew the value in the region and the default is what a reset would draw
//! there again (ADR 3725). A hybrid form holds the same value a second time: §K.2 binds the writer
//! of one,
//!
//! > The XFA field values shall be consistent with the corresponding V entries of the PDF field
//! > objects.
//!
//! and §12.5.6.23 binds the processor that applies a redaction to "remove all traces of the
//! specified content". So the value goes from each XFA place that is *this field's*, the three
//! the resource can hold it in:
//!
//! - **the `datasets` packet's data value the field binds**, found by XFA 3.3 chapter 4's binding
//!   (the template's `bind`, and the default `once` binding by name) exactly as the save that keeps
//!   §K.2's rule finds it ([`super::Datasets::keep`]);
//! - **the `form` packet's field**, the Form DOM written out (XFA 3.3 page 77's hierarchy of DOMs;
//!   page 262 says an unbound field's value is saved in it), found by the field's PDF name, which
//!   page 72 makes a SOM expression naming the Form DOM's containers;
//! - **the template's own `value`**, the field's default — the XFA counterpart of the `/DV` the
//!   redaction drops.
//!
//! **A value is emptied, never its node removed.** The binding is by name and by index among
//! same-named siblings, so taking a data value out of its data group would move every later
//! sibling of its name onto another field; an emptied data value is the null value, which is
//! what §K.2's consistency asks of a field whose `/V` is gone. A typed value's element (`text`,
//! `integer`, …) stays and its content goes, so the field keeps its content type.
//!
//! **Where the places cannot be found with certainty, the resource goes whole**, and the reason
//! is answered so the caller can say it: a form regenerated when opened or whose template is
//! dynamic, a packet stated twice, a template that takes elements from prototypes (a default may
//! lie in one other fields share), a template that does not name the field, a binding this module
//! does not follow, a configuration whose mapping rules it does not carry out or that does not
//! read, so that its rules cannot be seen, a data value another field outside the
//! region binds as well (emptying it would break §K.2's rule for that field), and a `form` packet
//! holding a field of the name that its path does not reach. Leaving the value would answer
//! neither clause, so an uncertain splice is never written.

use std::ops::Range;

use pdf_syntax::Document;
use pdf_syntax::object::{Object, ObjectId};

use super::{PacketError, Resource, packet, read_template};
use pdf_syntax::SyntaxError;
use xfa_form::template::{Class, Template};
use xfa_form::xml;

/// What a redaction leaves of a document's XFA resource.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Redacted {
    /// The packets holding a removed field's value, each stream with its new text; empty where
    /// no packet held one.
    Spliced(Vec<Rewritten>),
    /// The resource cannot be cleared with certainty and goes whole, for this reason.
    Whole(Unclearable),
}

/// Why a redaction cannot find every place the XFA resource holds a removed field's value, so the
/// resource goes whole (§12.5.6.23's "remove all traces"; ADR 6566). The `Display` is the sentence
/// a report carries.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum Unclearable {
    /// Table 29's `/NeedsRendering`: the form is a dynamic one, whose data this program does not
    /// bind.
    #[error(
        "the document asks to be regenerated when opened (Table 29's /NeedsRendering), so its XFA \
         form is a dynamic one whose data this program does not bind"
    )]
    NeedsRendering,
    /// The resource does not read.
    #[error(transparent)]
    Unread(PacketError),
    /// The `/XFA` entry is neither a stream nor an array of packets.
    #[error("the XFA entry is not a resource this program reads")]
    NotAResource,
    /// The template makes the form a dynamic one, for the reason given.
    #[error("its XFA form is a dynamic one: {0}")]
    Dynamic(&'static str),
    /// The template takes elements from prototypes (XFA 3.3 pages 225–232; ADR 4408).
    #[error(
        "its XFA template takes elements from prototypes (XFA 3.3 pages 225-232), so a field's \
         default may lie in an element other fields share"
    )]
    Prototyped,
    /// The configuration states a mapping rule this reader does not follow, in the configuration
    /// reader's own sentence.
    #[error("{0}")]
    ConfigNotFollowed(String),
    /// The catalog does not read.
    #[error(transparent)]
    Catalog(SyntaxError),
    /// A packet stream does not read.
    #[error(transparent)]
    PacketUnread(PacketError),
    /// The `config` packet does not read, so the mapping rules it may state are not seen.
    #[error("{0}, so mapping rules it may state are not seen")]
    ConfigUnread(PacketError),
    /// The resource states no `template` packet.
    #[error("the XFA resource has no template packet")]
    NoTemplate,
    /// The `form` packet holds no `form` element.
    #[error("the XFA form packet holds no form element")]
    NoFormElement,
    /// §K.2's array names a packet twice, and nothing says which one the form reads.
    #[error(
        "the XFA resource states its {packet} packet twice, and a value the second holds could \
         survive a redaction of the first"
    )]
    PacketTwice {
        /// The packet's name.
        packet: String,
    },
    /// The template names no field the removed field's name resolves to.
    #[error("its template names no field {field}")]
    NoSuchField {
        /// The removed field's qualified name.
        field: String,
    },
    /// The data the removed field binds is found by a rule this reader does not follow.
    #[error("the data field {field} binds is not found: {why}")]
    DataUnbound {
        /// The removed field's qualified name.
        field: String,
        /// The construction not followed, as the template reader names it.
        why: &'static str,
    },
    /// The `form` packet holds a field of the name that the field's path does not reach.
    #[error(
        "its form packet holds a field named as {field} is that the field's path does not reach"
    )]
    FormPathMissed {
        /// The removed field's qualified name.
        field: String,
    },
    /// A kept field binds the data value the redaction empties (§K.2; A834).
    #[error("its data value is bound by field {other} as well, which the redaction keeps")]
    SharedData {
        /// The kept field's qualified name.
        other: String,
    },
    /// A kept field binds its data by a rule this reader does not follow, so whether it shows the
    /// emptied value cannot be told.
    #[error(
        "field {other}, which the redaction keeps, binds its data by a rule this reader does not \
         follow ({why}), so it may show a value the redaction empties"
    )]
    KeptUnfollowed {
        /// The kept field's qualified name.
        other: String,
        /// The construction not followed, as the template reader names it.
        why: &'static str,
    },
}

/// One packet stream with every value of a removed field emptied.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rewritten {
    /// The stream: a packet of the array form, or the whole resource in the stream form.
    pub stream: ObjectId,
    /// Its decoded text, spliced: every byte the redaction did not empty is the producer's.
    pub text: String,
    /// The places emptied, each as a phrase naming the packet and the field, never the value.
    pub places: Vec<String>,
}

/// One packet as read: its stream, its text and its elements.
struct Packet {
    stream: ObjectId,
    text: String,
    tree: xml::Tree,
}

/// The ranges of one stream's text to empty, and the phrases naming them.
#[derive(Default)]
struct Splices {
    ranges: Vec<Range<usize>>,
    places: Vec<String>,
}

/// What a redaction that removed the widgets of `fields` — §12.7.4.2's qualified names — leaves
/// of the document's XFA resource; `None` where the document states none.
#[must_use]
pub fn redacted(document: &Document, fields: &[String]) -> Option<Redacted> {
    let stated = super::stated(document).filter(|stated| stated.resource)?;
    if fields.is_empty() {
        return Some(Redacted::Spliced(Vec::new()));
    }
    let whole = |reason: Unclearable| Some(Redacted::Whole(reason));
    if stated.needs_rendering {
        return whole(Unclearable::NeedsRendering);
    }
    let resource = match Resource::read(document) {
        Some(Ok(resource)) => resource,
        Some(Err(error)) => return whole(Unclearable::Unread(error)),
        None => return whole(Unclearable::NotAResource),
    };
    if let Some(why) = resource.template.dynamic() {
        return whole(Unclearable::Dynamic(why));
    }
    // XFA 3.3 pages 229-231: an element that uses a prototype holds what it inherits nowhere in
    // its own text, so a field's default may lie in a prototype other fields share, and emptying
    // it in place would empty it for every one of them (ADR 4408).
    if resource.template.prototyped() {
        return whole(Unclearable::Prototyped);
    }
    if let Some(reason) = resource.config.unfollowed() {
        return whole(Unclearable::ConfigNotFollowed(reason));
    }
    let (template_packet, form_packet) = match other_packets(document, &resource) {
        Ok(packets) => packets,
        Err(reason) => return whole(reason),
    };
    match splices(
        document,
        &resource,
        &template_packet,
        form_packet.as_ref(),
        fields,
    ) {
        Ok(by_stream) => Some(Redacted::Spliced(rewritten(
            &resource,
            &template_packet,
            form_packet.as_ref(),
            by_stream,
        ))),
        Err(reason) => whole(reason),
    }
}

/// The template's packet and the `form` packet where the resource holds one: in the stream form
/// both are elements of the one document the `datasets` packet is read from, and in the array
/// form each is a stream of its own.
fn other_packets(
    document: &Document,
    resource: &Resource,
) -> Result<(Packet, Option<(Packet, usize)>), Unclearable> {
    let datasets = &resource.datasets;
    let catalog = document.catalog().map_err(Unclearable::Catalog)?;
    let form = document.get_key(&catalog, "AcroForm");
    let entry = form
        .as_dict()
        .map_or(Object::Null, |form| document.get_key(form, "XFA"));
    let Object::Array(packets) = entry else {
        // The stream form: one document, which `Resource::read` parsed as the datasets packet.
        repeated(
            datasets
                .tree()
                .get(0)
                .map_or_default(|root| root.children.as_slice())
                .iter()
                .filter_map(|&child| datasets.tree().get(child))
                .map(|element| element.local.as_str()),
        )?;
        let whole = || Packet {
            stream: resource.datasets_stream,
            text: datasets.text().to_owned(),
            tree: datasets.tree().clone(),
        };
        let form = datasets.tree().child(0, "form").map(|root| (whole(), root));
        return Ok((whole(), form));
    };
    let named = |wanted: &str| {
        packets
            .as_chunks::<2>()
            .0
            .iter()
            .find_map(|pair| match pair {
                [Object::String(name), Object::Reference(id)]
                    if pdf_syntax::text_string(name) == wanted =>
                {
                    Some(*id)
                }
                _ => None,
            })
    };
    let read = |id: ObjectId, name: &'static str| {
        packet(document, id, name)
            .map(|(text, tree)| Packet {
                stream: id,
                text,
                tree,
            })
            .map_err(Unclearable::PacketUnread)
    };
    repeated(
        packets
            .as_chunks::<2>()
            .0
            .iter()
            .filter_map(|pair| match pair {
                [Object::String(name), _] => Some(pdf_syntax::text_string(name)),
                _ => None,
            }),
    )?;
    // A `config` packet that does not read may state mapping rules `config.unfollowed()` would
    // have refused, and `Resource::read` reads such a form with the defaults instead.
    if let Some(id) = named("config") {
        packet(document, id, "config").map_err(Unclearable::ConfigUnread)?;
    }
    let template_id = named("template").ok_or(Unclearable::NoTemplate)?;
    let template = read(template_id, "template")?;
    let form = match named("form") {
        Some(id) => {
            let form = read(id, "form")?;
            let root = form.tree.first("form").ok_or(Unclearable::NoFormElement)?;
            Some((form, root))
        }
        None => None,
    };
    Ok((template, form))
}

/// Refuses a packet name stated twice: the resource is read by the first of each name, so a value
/// a second `datasets`, `form` or `template` holds would be left by a splice of the first, and
/// nothing in §K.2 says which of two is the form's (review 2489-Z11).
fn repeated<N: AsRef<str>>(names: impl Iterator<Item = N>) -> Result<(), Unclearable> {
    let mut seen = std::collections::HashSet::new();
    for name in names {
        if !seen.insert(name.as_ref().to_owned()) {
            return Err(Unclearable::PacketTwice {
                packet: name.as_ref().to_owned(),
            });
        }
    }
    Ok(())
}

/// Every range to empty, by stream, for the values of `fields` in the three places.
fn splices(
    document: &Document,
    resource: &Resource,
    template_packet: &Packet,
    form_packet: Option<&(Packet, usize)>,
    fields: &[String],
) -> Result<Vec<(ObjectId, Splices)>, Unclearable> {
    let template = &resource.template;
    let datasets = &resource.datasets;
    let form_template = form_packet.map(|(packet, root)| {
        (
            packet,
            read_template(document, packet.stream, &packet.tree, *root),
        )
    });
    let mut by_stream: Vec<(ObjectId, Splices)> = Vec::new();
    let mut emptied_data: Vec<usize> = Vec::new();
    for field in fields {
        let target = template
            .resolve(field)
            .ok_or_else(|| Unclearable::NoSuchField {
                field: field.clone(),
            })?;

        let ranges = value_ranges(&template_packet.tree, template, target);
        if !ranges.is_empty() {
            let splices = splices_of(&mut by_stream, template_packet.stream);
            splices.ranges.extend(ranges);
            splices
                .places
                .push(format!("the template's default value of field {field}"));
        }

        let bound = datasets
            .bound(template, target)
            .map_err(|why| Unclearable::DataUnbound {
                field: field.clone(),
                why,
            })?;
        if let Some(element) = bound
            && let Some(range) = datasets.tree().get(element).and_then(content)
        {
            emptied_data.push(element);
            let splices = splices_of(&mut by_stream, resource.datasets_stream);
            splices.ranges.push(range);
            splices
                .places
                .push(format!("the datasets packet's data value of field {field}"));
        }

        if let Some((packet, form)) = &form_template {
            let ranges = match form.resolve(field) {
                Some(found) => value_ranges(&packet.tree, form, found),
                None if names_a_field(&packet.tree, field) => {
                    return Err(Unclearable::FormPathMissed {
                        field: field.clone(),
                    });
                }
                None => Vec::new(),
            };
            if !ranges.is_empty() {
                let splices = splices_of(&mut by_stream, packet.stream);
                splices.ranges.extend(ranges);
                splices
                    .places
                    .push(format!("the form packet's value of field {field}"));
            }
        }
    }
    shared_elsewhere(document, template, datasets, fields, &emptied_data)?;
    Ok(by_stream)
}

/// The splices of `stream`, added where it has none yet.
fn splices_of(by_stream: &mut Vec<(ObjectId, Splices)>, stream: ObjectId) -> &mut Splices {
    let index = if let Some(index) = by_stream.iter().position(|(id, _)| *id == stream) {
        index
    } else {
        by_stream.push((stream, Splices::default()));
        by_stream.len().saturating_sub(1)
    };
    // `index` is a position the vector holds: found by `position`, or the element just pushed.
    &mut by_stream[index].1
}

/// Refuses a splice that would empty a data value a field outside the redaction binds too: §K.2
/// would then be broken for that field, whose `/V` the redaction keeps.
///
/// A kept field whose binding [`super::Datasets::bound`] does not follow is refused as well: what
/// it binds cannot be told, so neither can whether it shares a value the splice empties, and the
/// answer that cannot leave a kept field showing removed data is the one that sends the resource
/// whole (ADR 6400). A name that resolves to a node displaying no data value — one that is no
/// field or exclusion group, or one of the page background, which takes no part in data binding —
/// shares none, and is passed over as `bound` itself says.
fn shared_elsewhere(
    document: &Document,
    template: &Template,
    datasets: &super::Datasets,
    fields: &[String],
    emptied: &[usize],
) -> Result<(), Unclearable> {
    if emptied.is_empty() {
        return Ok(());
    }
    for other in crate::view::widgets_by_field_name(document).keys() {
        // The template resolves a name given as text.
        let other = other.to_string();
        if fields.contains(&other) {
            continue;
        }
        let Some(target) = template.resolve(&other) else {
            continue;
        };
        let displays_data = template
            .get(target)
            .is_some_and(|node| matches!(node.class, Class::Field | Class::ExclGroup))
            && !template.in_page_background(target);
        if !displays_data {
            continue;
        }
        match datasets.bound(template, target) {
            Ok(Some(element)) if emptied.contains(&element) => {
                return Err(Unclearable::SharedData { other });
            }
            Ok(_) => {}
            Err(why) => {
                return Err(Unclearable::KeptUnfollowed { other, why });
            }
        }
    }
    Ok(())
}

/// Whether any field or exclusion group of the packet is named as the last step of `field`.
fn names_a_field(tree: &xml::Tree, field: &str) -> bool {
    // not a repair: a step of a name this program holds, not a value the file states.
    let last = field.rsplit('.').next().unwrap_or(field);
    let name = last.split_once('[').map_or(last, |(name, _)| name);
    tree.elements.iter().any(|element| {
        matches!(element.local.as_str(), "field" | "exclGroup")
            && element.attribute("name") == Some(name)
    })
}

/// The content of an element, where it has any.
fn content(element: &xml::Element) -> Option<Range<usize>> {
    element.content.clone().filter(|range| !range.is_empty())
}

/// The ranges that hold the value of container `target` of `template`, read from `tree`: the
/// content of each element its `value` holds — the typed element kept, its content emptied — and
/// for an exclusion group the same of each of its fields.
fn value_ranges(tree: &xml::Tree, template: &Template, target: usize) -> Vec<Range<usize>> {
    let mut out = Vec::new();
    let mut pending = vec![target];
    while let Some(at) = pending.pop() {
        let Some(container) = template.get(at) else {
            continue;
        };
        match container.class {
            Class::ExclGroup => pending.extend(container.children.iter().copied()),
            Class::Field => {}
            _ => continue,
        }
        let Some(value) = tree
            .child(container.element, "value")
            .and_then(|value| tree.get(value))
        else {
            continue;
        };
        if !value.text.trim().is_empty() {
            out.extend(content(value));
            continue;
        }
        out.extend(
            value
                .children
                .iter()
                .filter_map(|&child| tree.get(child).and_then(content)),
        );
    }
    out
}

/// Each stream's text with its ranges emptied, the packets read once more by stream.
fn rewritten(
    resource: &Resource,
    template_packet: &Packet,
    form_packet: Option<&(Packet, usize)>,
    by_stream: Vec<(ObjectId, Splices)>,
) -> Vec<Rewritten> {
    let text_of = |stream: ObjectId| -> &str {
        if stream == resource.datasets_stream {
            resource.datasets.text()
        } else if stream == template_packet.stream {
            &template_packet.text
        } else {
            form_packet.map_or("", |(packet, _)| packet.text.as_str())
        }
    };
    by_stream
        .into_iter()
        .map(|(stream, splices)| Rewritten {
            stream,
            text: emptied(text_of(stream), splices.ranges),
            places: splices.places,
        })
        .collect()
}

/// `text` with every range emptied; a range inside another is the other's.
fn emptied(text: &str, mut ranges: Vec<Range<usize>>) -> String {
    ranges.sort_by_key(|range| (range.start, std::cmp::Reverse(range.end)));
    let mut out = String::with_capacity(text.len());
    let mut from = 0;
    for range in ranges {
        if range.start < from {
            continue;
        }
        // not a repair: the ranges are the parser's own, on character boundaries of `text`.
        out.push_str(text.get(from..range.start).unwrap_or_default());
        from = range.end;
    }
    // not a repair: as above, the end of the last range this parser handed out.
    out.push_str(text.get(from..).unwrap_or_default());
    out
}

#[cfg(test)]
mod tests {
    use super::{Redacted, emptied, redacted};
    use pdf_syntax::Document;

    /// A one-page document whose `AcroForm` holds the text field `form1[0].F[0]` and whose
    /// `/XFA` is the array `xfa`, written with `packets` as objects 5 onwards.
    fn hybrid(xfa: &str, packets: &[&str]) -> Document {
        hybrid_with_widgets(xfa, packets, &[])
    }

    /// [`hybrid`], its field `form1[0]` the parent of one text field widget for each name of
    /// `kids`, written after the packets.
    #[expect(
        clippy::arithmetic_side_effects,
        reason = "a fixture of a few objects of a few hundred bytes: no length or number is near \
                  usize's bound"
    )]
    fn hybrid_with_widgets(xfa: &str, packets: &[&str], kids: &[&str]) -> Document {
        use std::fmt::Write as _;
        let first_kid = 5 + packets.len();
        let references: Vec<String> = (first_kid..first_kid + kids.len())
            .map(|number| format!("{number} 0 R"))
            .collect();
        let mut objects = vec![
            format!("<< /Type /Catalog /Pages 2 0 R /AcroForm << /Fields [4 0 R] /XFA {xfa} >> >>"),
            "<< /Type /Pages /Kids [3 0 R] /Count 1 >>".to_owned(),
            format!(
                "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Annots [{}] >>",
                references.join(" ")
            ),
            format!(
                "<< /FT /Tx /T (form1[0]) /Kids [{}] >>",
                references.join(" ")
            ),
        ];
        for packet in packets {
            objects.push(format!(
                "<< /Length {} >>\nstream\n{packet}\nendstream",
                packet.len() + 1
            ));
        }
        for kid in kids {
            objects.push(format!(
                "<< /FT /Tx /T ({kid}) /Parent 4 0 R /Type /Annot /Subtype /Widget \
                 /Rect [0 0 10 10] /P 3 0 R >>"
            ));
        }
        let mut out = String::from("%PDF-1.7\n");
        let mut offsets = Vec::new();
        for (index, body) in objects.iter().enumerate() {
            offsets.push(out.len());
            let _ = write!(out, "{} 0 obj\n{body}\nendobj\n", index + 1);
        }
        let xref_at = out.len();
        let _ = write!(out, "xref\n0 {}\n0000000000 65535 f \n", objects.len() + 1);
        for offset in &offsets {
            let _ = writeln!(out, "{offset:010} 00000 n ");
        }
        let _ = write!(
            out,
            "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref_at}\n%%EOF\n",
            objects.len() + 1
        );
        Document::open(out.into_bytes()).expect("the fixture opens")
    }

    const TEMPLATE: &str = "<template xmlns=\"http://www.xfa.org/schema/xfa-template/3.3/\">\
        <subform name=\"form1\"><field name=\"F\"><ui><textEdit/></ui></field></subform>\
        </template>";

    fn datasets(value: &str) -> String {
        format!(
            "<xfa:datasets xmlns:xfa=\"http://www.xfa.org/schema/xfa-data/1.0/\"><xfa:data>\
             <form1><F>{value}</F></form1></xfa:data></xfa:datasets>"
        )
    }

    fn redacting_f(document: &Document) -> Option<Redacted> {
        redacted(document, &["form1[0].F[0]".to_owned()])
    }

    /// The fixture itself splices: one `datasets` packet, the field's data value emptied.
    #[test]
    fn one_datasets_packet_is_spliced() {
        let first = datasets("secret");
        let document = hybrid("[(template) 5 0 R (datasets) 6 0 R]", &[TEMPLATE, &first]);
        assert!(
            matches!(redacting_f(&document), Some(Redacted::Spliced(_))),
            "{:?}",
            redacting_f(&document)
        );
    }

    /// §K.2's array names each packet, and nothing in it says which of two `datasets` entries is
    /// the form's data, so a value the second holds could survive a splice of the first: the
    /// resource goes whole (§12.5.6.23's "remove all traces"; review 2489-Z11).
    #[test]
    fn a_second_datasets_packet_sends_the_resource_whole() {
        let (first, second) = (datasets("-"), datasets("secret"));
        let document = hybrid(
            "[(template) 5 0 R (datasets) 6 0 R (datasets) 7 0 R]",
            &[TEMPLATE, &first, &second],
        );
        let Some(Redacted::Whole(reason)) = redacting_f(&document) else {
            panic!("a second datasets packet sends the resource whole");
        };
        assert_eq!(
            reason,
            super::Unclearable::PacketTwice {
                packet: "datasets".to_owned()
            }
        );
        assert_eq!(
            reason.to_string(),
            "the XFA resource states its datasets packet twice, and a value the second holds \
             could survive a redaction of the first"
        );
    }

    /// A stated `config` packet that does not read may hold mapping rules the redaction cannot
    /// see, so certainty is lost and the resource goes whole, the packet named (2489-Z11).
    #[test]
    fn an_unreadable_config_sends_the_resource_whole() {
        let first = datasets("secret");
        let document = hybrid(
            "[(template) 5 0 R (datasets) 6 0 R (config) 7 0 R]",
            &[TEMPLATE, &first, "<config><broken></config>"],
        );
        let outcome = redacting_f(&document);
        assert!(
            matches!(&outcome, Some(Redacted::Whole(reason @ super::Unclearable::ConfigUnread(error)))
                if reason.to_string()
                    == format!("{error}, so mapping rules it may state are not seen")),
            "{outcome:?}"
        );
        // Reading the form sets the packet aside under the defaults, and says so at its stream.
        assert!(super::Resource::read(&document).is_some_and(|read| read.is_ok()));
        assert!(
            document.repairs().iter().any(|repair| {
                repair.class.name == crate::repair::XFA_CONFIG_UNREADABLE.name
                    && repair.at == pdf_syntax::Site::Object(pdf_syntax::ObjectId::new(7, 0))
            }),
            "{:?}",
            document.repairs()
        );
    }

    /// XFA 3.3 page 230, Example 6.11: a field that uses a prototype field inherits its `value`,
    /// the default the redaction empties, from an element other fields may use too, so the
    /// resource goes whole rather than empty it for each (ADR 4408).
    #[test]
    fn a_template_with_prototypes_sends_the_resource_whole() {
        const PROTOTYPED: &str = "<template xmlns=\"http://www.xfa.org/schema/xfa-template/3.3/\">\
            <subform name=\"form1\"><proto><field id=\"P\"><value><text>secret</text></value>\
            </field></proto><field name=\"F\" use=\"#P\"><ui><textEdit/></ui></field></subform>\
            </template>";
        let first = datasets("secret");
        let document = hybrid("[(template) 5 0 R (datasets) 6 0 R]", &[PROTOTYPED, &first]);
        let outcome = redacting_f(&document);
        assert_eq!(
            outcome,
            Some(Redacted::Whole(super::Unclearable::Prototyped)),
            "{outcome:?}"
        );
    }

    #[test]
    fn a_range_inside_another_is_the_other_s() {
        assert_eq!(emptied("<a><b>x</b>y</a>", vec![6..7, 3..12]), "<a></a>");
    }

    #[test]
    fn every_byte_outside_the_ranges_is_kept() {
        assert_eq!(
            emptied("<v>1</v><w>2</w>", vec![11..12, 3..4]),
            "<v></v><w></w>"
        );
    }

    /// The redaction empties `F`'s data value, so a kept field that displays the same value would
    /// show what was removed (§K.2, A834): where `G` binds that value the resource goes whole, and
    /// where `G`'s binding is one `Datasets::bound` does not follow — a `[*]` step — whether it
    /// does cannot be told, so it goes whole as well, naming `G`. A `G` bound elsewhere is spliced.
    #[test]
    fn a_kept_field_whose_binding_is_not_followed_sends_the_resource_whole() {
        let redacting_f_beside = |binding: &str| {
            let template = format!(
                "<template xmlns=\"http://www.xfa.org/schema/xfa-template/3.3/\">\
                 <subform name=\"form1\"><field name=\"F\"><ui><textEdit/></ui></field>\
                 <field name=\"G\"><ui><textEdit/></ui>{binding}</field></subform></template>"
            );
            let data = "<xfa:datasets xmlns:xfa=\"http://www.xfa.org/schema/xfa-data/1.0/\">\
                        <xfa:data><form1><F>secret</F><H>kept</H></form1></xfa:data>\
                        </xfa:datasets>";
            let document = hybrid_with_widgets(
                "[(template) 5 0 R (datasets) 6 0 R]",
                &[&template, data],
                &["F[0]", "G[0]"],
            );
            redacting_f(&document)
        };
        let unfollowed = redacting_f_beside("<bind match=\"dataRef\" ref=\"$record.F[*]\"/>");
        assert!(
            matches!(&unfollowed, Some(Redacted::Whole(super::Unclearable::KeptUnfollowed {
                other, ..
            })) if other == "form1[0].G[0]"),
            "{unfollowed:?}"
        );
        let shared = redacting_f_beside("<bind match=\"dataRef\" ref=\"$record.F\"/>");
        let Some(Redacted::Whole(reason)) = shared else {
            panic!("a kept field binding the emptied value sends the resource whole");
        };
        assert_eq!(
            reason,
            super::Unclearable::SharedData {
                other: "form1[0].G[0]".to_owned()
            }
        );
        assert_eq!(
            reason.to_string(),
            "its data value is bound by field form1[0].G[0] as well, which the redaction keeps"
        );
        let elsewhere = redacting_f_beside("<bind match=\"dataRef\" ref=\"$record.H\"/>");
        assert!(
            matches!(&elsewhere, Some(Redacted::Spliced(rewritten)) if !rewritten.is_empty()),
            "{elsewhere:?}"
        );
    }
}
