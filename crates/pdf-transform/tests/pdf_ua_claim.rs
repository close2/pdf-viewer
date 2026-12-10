//! `doc/todo/81`'s gate, in its first form: every operation of ours over a document claiming PDF/UA
//! either keeps the identification and meets the part as `pdf_model::pdfua::check` reads it, or
//! drops the identification and names the loss. A third outcome — a file still claiming a part
//! the operation did not show it kept — fails.
//!
//! The inputs are built here by hand, each entry from the clause that asks for it: ISO 14289-1
//! clause 5 and ISO 14289-2 clause 5's identification, part 1 section 7.1's `dc:title` and
//! `/DisplayDocTitle`, ISO 32000-2 §14.7's structure tree with a parent tree reaching each page's
//! one marked-content sequence, and part 1 section 7.18.3's `/Tabs /S`. The PDF Association's and
//! veraPDF's CC BY 4.0 samples are evidence run outside the tree; nothing of theirs is committed.

#![expect(
    clippy::expect_used,
    clippy::panic,
    clippy::print_stderr,
    reason = "test code: a fixture that cannot exercise the rule must fail loudly, and the gate \
              prints each operation's verdict"
)]

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::Command;

use pdf_archive::{Flavour, Level, Target};
use pdf_model::Pages;
use pdf_model::pdfua::{self, Claim, Settlement, Unshown};
use pdf_model::xmp::{PDFUAID, Xmp};
use pdf_syntax::Document;
use pdf_syntax::object::Object;
use pdf_syntax::serialize::{ObjectStreams, Streams};
use pdf_transform::archive::{ArchivePlan, Authorisations, FormAnswers};
use pdf_transform::attachments::{Action, AttachmentsPlan, OnPage, Payload};
use pdf_transform::merge::{Input, MergePlan};
use pdf_transform::optimize::OptimizePlan;
use pdf_transform::optimize_images::ImageRecompression;
use pdf_transform::pages::{Angle, PagesPlan};
use pdf_transform::range::Selection;
use pdf_transform::redact::{OnRefusal, RedactPlan};
use pdf_transform::split::{Pieces, SplitPlan};
use pdf_transform::tool::ToolOutputs;
use pdf_transform::update::{Edit, InfoEntry, UpdatePlan};
use pdf_transform::{Budget, MemorySinks, Plan, Policy, Refusal, Report, Source, apply};

/// Which part a fixture claims.
#[derive(Clone, Copy)]
enum Part {
    One,
    Two,
}

/// A two-page document claiming `part`, each page one tagged `P`, and page 2 carrying `annots`.
fn claiming(part: Part, annots: &str) -> Vec<u8> {
    fixture(part, annots, "en", "P")
}

/// [`claiming`], in the catalog language `lang` (ISO 32000-2 §14.9.2.2), with each page's one
/// element of type `kind`.
///
/// Part 2's `Document` is in the PDF 2.0 namespace, which ISO 14289-2 section 8.2.5.2 requires: "The
/// namespace for that element shall be specified as the PDF 2.0 namespace".
fn fixture(part: Part, annots: &str, lang: &str, kind: &str) -> Vec<u8> {
    build(part, annots, lang, kind, Marks::Text)
}

/// What each page's one marked-content sequence draws.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Marks {
    /// A word in the standard 14 font Helvetica, which the file does not embed.
    Text,
    /// A line, tagged as a `Figure` with an alternate description (ISO 14289-1 section 7.3), so
    /// that the page shows nothing a font decides and an archival conversion has no font to embed.
    Line,
}

/// A two-page document claiming `part`, each page drawing one line inside one `Figure`.
fn drawn(part: Part) -> Vec<u8> {
    build(part, "", "en", "Figure", Marks::Line)
}

/// [`fixture`], with each page's marks.
fn build(part: Part, annots: &str, lang: &str, kind: &str, marks: Marks) -> Vec<u8> {
    build_with(part, (annots, lang, kind, marks), REDACT, &[])
}

/// Object 14, the `/Redact` annotation page 2 carries where `annots` names it: its region holds
/// page 2's word.
const REDACT: &str = "<< /Type /Annot /Subtype /Redact /Rect [15 90 120 120] /P 4 0 R >>";

/// [`build`], with object 14 written as `redact` and `extra` written from object 16 on.
fn build_with(
    part: Part,
    (annots, lang, kind, marks): (&str, &str, &str, Marks),
    redact: &str,
    extra: &[String],
) -> Vec<u8> {
    let (header, identification) = match part {
        Part::One => ("%PDF-1.7", "<pdfuaid:part>1</pdfuaid:part>"),
        Part::Two => (
            "%PDF-2.0",
            "<pdfuaid:part>2</pdfuaid:part><pdfuaid:rev>2024</pdfuaid:rev>",
        ),
    };
    let packet = format!(
        "<?xpacket begin=\"\u{feff}\" id=\"W5M0MpCehiHzreSzNTczkc9d\"?>\
<x:xmpmeta xmlns:x=\"adobe:ns:meta/\"><rdf:RDF xmlns:rdf=\"http://www.w3.org/1999/02/22-rdf-syntax-ns#\">\
<rdf:Description rdf:about=\"\" xmlns:dc=\"http://purl.org/dc/elements/1.1/\" \
xmlns:pdfuaid=\"http://www.aiim.org/pdfua/ns/id/\">\
<dc:title><rdf:Alt><rdf:li xml:lang=\"x-default\">Two pages</rdf:li></rdf:Alt></dc:title>\
{identification}</rdf:Description></rdf:RDF></x:xmpmeta><?xpacket end=\"w\"?>"
    );
    let content = |word: &str| {
        let body = match marks {
            // Rendering mode 3: the fixture's Helvetica embeds no program, which part 1 section
            // 7.21.4.1's NOTE 2 exempts only for text that is not rendered (ADR 4687), and what
            // these fixtures exercise is the structure, not the glyphs.
            Marks::Text => {
                format!("/P <</MCID 0>> BDC BT 3 Tr /F1 12 Tf 20 100 Td ({word}) Tj ET EMC")
            }
            Marks::Line => "/Figure <</MCID 0>> BDC 0 G 20 20 m 180 180 l S EMC".to_owned(),
        };
        format!("<< /Length {} >>\nstream\n{body}\nendstream", body.len())
    };
    let resources = match marks {
        Marks::Text => "/Font << /F1 11 0 R >>",
        Marks::Line => "",
    };
    // Part 1 section 7.3: "Figure tags shall include an alternative representation or replacement
    // text that represents the contents marked with the Figure tag".
    let alternate = match marks {
        Marks::Text => "",
        Marks::Line => "/Alt (A diagonal line) ",
    };
    let page = |contents: u32, parents: u32, extra: &str| {
        format!(
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 200 200] /Resources << {resources} >> \
             /Contents {contents} 0 R /StructParents {parents} /Tabs /S {extra}>>"
        )
    };
    let annots_entry = if annots.is_empty() {
        String::new()
    } else {
        format!("/Annots [{annots}] ")
    };
    let namespace = match part {
        Part::One => "",
        Part::Two => "/NS 15 0 R ",
    };
    let namespaces = match part {
        Part::One => "",
        Part::Two => "/Namespaces [15 0 R] ",
    };
    let mut objects = vec![
        format!(
            "<< /Type /Catalog /Pages 2 0 R /Metadata 5 0 R /StructTreeRoot 6 0 R /MarkInfo << \
             /Marked true >> /Lang ({lang}) /ViewerPreferences << /DisplayDocTitle true >> >>"
        ),
        "<< /Type /Pages /Kids [3 0 R 4 0 R] /Count 2 >>".to_owned(),
        page(9, 0, ""),
        page(10, 1, &annots_entry),
        format!(
            "<< /Type /Metadata /Subtype /XML /Length {} >>\nstream\n{packet}\nendstream",
            packet.len()
        ),
        format!(
            "<< /Type /StructTreeRoot /K 7 0 R /ParentTree 12 0 R /ParentTreeNextKey 2 \
             {namespaces}>>"
        ),
        format!("<< /Type /StructElem /S /Document {namespace}/P 6 0 R /K [8 0 R 13 0 R] >>"),
        format!("<< /Type /StructElem /S /{kind} /P 7 0 R /Pg 3 0 R {alternate}/K 0 >>"),
        content("One"),
        content("Two"),
        "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>".to_owned(),
        "<< /Nums [0 [8 0 R] 1 [13 0 R]] >>".to_owned(),
        format!("<< /Type /StructElem /S /{kind} /P 7 0 R /Pg 4 0 R {alternate}/K 0 >>"),
        redact.to_owned(),
        "<< /Type /Namespace /NS (http://iso.org/pdf2/ssn) >>".to_owned(),
    ];
    objects.extend(extra.iter().cloned());
    let mut out = format!("{header}\n");
    let mut offsets = Vec::new();
    for (index, body) in objects.iter().enumerate() {
        offsets.push(out.len());
        let _ = write!(out, "{} 0 obj\n{body}\nendobj\n", index.saturating_add(1));
    }
    let xref = out.len();
    let _ = write!(
        out,
        "xref\n0 {}\n0000000000 65535 f \n",
        objects.len().saturating_add(1)
    );
    for offset in &offsets {
        let _ = writeln!(out, "{offset:010} 00000 n ");
    }
    let _ = write!(
        out,
        "trailer\n<< /Size {} /Root 1 0 R /ID [<0123456789abcdef0123456789abcdef> \
         <0123456789abcdef0123456789abcdef>] >>\nstartxref\n{xref}\n%%EOF\n",
        objects.len().saturating_add(1)
    );
    out.into_bytes()
}

fn pages(text: &str) -> Selection {
    text.parse().expect("a selection")
}

/// Every operation `doc/todo/81` section 1 lists that this crate performs, by name, whichever part
/// the document claims. The archive converts to each of PDF/A-2b, 2u, 2a and 4 whatever the
/// header: a conversion the target cannot take is a refusal, which writes no claim.
#[expect(
    clippy::too_many_lines,
    reason = "one list, one entry per operation of doc/todo/81 section 1, read top to bottom"
)]
fn seam_operations() -> Vec<(&'static str, Plan, bool)> {
    let names = || "out.pdf".parse().expect("a pattern");
    let attach = |on_page: Option<OnPage>| {
        Plan::Attachments(AttachmentsPlan {
            source: 0,
            action: Action::Attach {
                payload: Payload::new(b"a note".to_vec()),
                name: "note.txt".to_owned(),
                description: None,
                date: None,
                names: names(),
                on_page,
            },
        })
    };
    let update = |edit: Edit| {
        Plan::Update(UpdatePlan {
            source: 0,
            edit,
            names: names(),
        })
    };
    let title = |value: Option<&str>| {
        update(Edit::SetInformation {
            entries: vec![InfoEntry {
                key: "Title".to_owned(),
                value: value.map(str::to_owned),
            }],
        })
    };
    vec![
        (
            "split",
            Plan::Split(SplitPlan {
                source: 0,
                pages: pages("1-end"),
                pieces: Pieces::EachPage,
                names: "piece-%d.pdf".parse().expect("a pattern"),
            }),
            false,
        ),
        (
            "merge",
            Plan::Merge(MergePlan {
                inputs: vec![
                    Input {
                        source: 0,
                        pages: pages("1-end"),
                    },
                    Input {
                        source: 1,
                        pages: pages("1-end"),
                    },
                ],
                collate: false,
                information: Vec::new(),
                names: names(),
            }),
            true,
        ),
        (
            "pages --rotate",
            Plan::Pages(PagesPlan {
                source: 0,
                edits: vec![pdf_transform::pages::Edit::Rotate {
                    angle: Angle::Absolute(90),
                    pages: pages("1"),
                }],
                names: names(),
            }),
            false,
        ),
        (
            "optimize",
            Plan::Optimize(OptimizePlan {
                source: 0,
                names: names(),
                prune: true,
                object_streams: ObjectStreams::DEFAULT,
                streams: Streams::DEFAULT,
                linearize: false,
                images: None,
            }),
            false,
        ),
        (
            "optimize --images",
            Plan::Optimize(OptimizePlan {
                source: 0,
                names: names(),
                prune: true,
                object_streams: ObjectStreams::DEFAULT,
                streams: Streams::DEFAULT,
                linearize: false,
                images: Some(ImageRecompression { quality: 75 }),
            }),
            false,
        ),
        (
            "redact",
            Plan::Redact(RedactPlan {
                source: 0,
                names: names(),
                image_samples: None,
                on_refusal: OnRefusal::WriteNothing,
            }),
            false,
        ),
        ("attachments --attach", attach(None), false),
        (
            "attachments --remove",
            Plan::Attachments(AttachmentsPlan {
                source: 0,
                action: Action::RemoveAt {
                    ordinal: 1,
                    names: names(),
                },
            }),
            false,
        ),
        (
            "attachments --attach --to-page",
            attach(Some(OnPage {
                page: 1,
                rect: None,
                icon: None,
                language: None,
            })),
            false,
        ),
        (
            "update DeletePage",
            update(Edit::DeletePage { page: 1 }),
            false,
        ),
        (
            "update InsertPages",
            update(Edit::InsertPages { from: 1, at: 1 }),
            true,
        ),
        (
            "update ReplacePage",
            update(Edit::ReplacePage { from: 1, page: 1 }),
            true,
        ),
        (
            "update SetInformation Title",
            title(Some("Another title")),
            false,
        ),
        ("update SetInformation Title removed", title(None), false),
    ]
}

/// A verb as the library reaches it: one of the seam's plans, or a conversion through the
/// converter's own entry (ADR 5725).
#[derive(Debug, Clone)]
enum Job {
    /// Every operation but the conversion.
    Seam(Plan),
    /// The conversion.
    Archive(ArchivePlan),
}

/// [`seam_operations`], then the archive's four targets.
fn operations() -> Vec<(&'static str, Job, bool)> {
    let mut all: Vec<(&'static str, Job, bool)> = seam_operations()
        .into_iter()
        .map(|(name, plan, second)| (name, Job::Seam(plan), second))
        .collect();
    all.extend([
        ("archive 2b", archive(Target::Two(Level::B)), false),
        ("archive 2u", archive(Target::Two(Level::U)), false),
        ("archive 2a", archive(Target::Two(Level::A)), false),
        ("archive 4", archive(Target::Four(Flavour::Plain)), false),
    ]);
    all
}

/// An archival conversion to `target`, authorising nothing.
fn archive(target: Target) -> Job {
    Job::Archive(ArchivePlan {
        source: 0,
        names: "out.pdf".parse().expect("a pattern"),
        target,
        authorised: Authorisations::default(),
        profile: None,
        press: None,
        substitute_fonts: true,
        supplied_fonts: BTreeMap::new(),
        cjk_pack: None,
        lgc_pack: None,
        departures: Vec::new(),
        claim_conformance: false,
        forms: FormAnswers::default(),
        derivations: Vec::new(),
        supplies: Vec::new(),
        preservations: Vec::new(),
        annotation_flags: None,
        resolutions: Vec::new(),
        tool_outputs: ToolOutputs::new(),
        external_data: BTreeMap::new(),
        clock: pdf_transform::archive::Clock::System,
    })
}

/// Each output a plan wrote, by name.
type Outputs = Vec<(String, Vec<u8>)>;

/// What one operation did to one input's claim: `Ok` for each output, or the refusal.
fn run(bytes: &[u8], job: &Job, second: bool) -> Result<(Report, Outputs), Refusal> {
    let sinks = MemorySinks::new();
    let mut sources = vec![Source::new(bytes.to_vec())];
    if second {
        sources.push(Source::new(bytes.to_vec()));
    }
    let report = match job {
        Job::Seam(plan) => apply(
            plan,
            &sources,
            &sinks,
            &Policy::default(),
            &Budget::default(),
        )?,
        Job::Archive(plan) => {
            let borrowed: Vec<&Source> = sources.iter().collect();
            pdf_transform::archive::convert(
                plan,
                &borrowed,
                &sinks,
                &Policy::default(),
                &Budget::default(),
            )?
            .report
        }
    };
    Ok((report, sinks.into_outputs()))
}

/// ADR 4219's whole copy of `bytes`, with nothing edited and its encryption carried
/// (`pdf_syntax::write::fresh_copy`): the copy the viewer's save writes where §7.5.6's update is
/// refused.
fn fresh_copy(bytes: &[u8]) -> Result<Vec<u8>, String> {
    let document = Document::open(bytes.to_vec()).map_err(|error| error.to_string())?;
    pdf_syntax::write::fresh_copy(
        &document,
        &BTreeMap::new(),
        &[],
        &pdf_syntax::object::Dictionary::new(),
        pdf_syntax::write::CopyEncryption::Carried,
        &mut pdf_syntax::SystemEntropy,
    )
    .map(|copy| copy.bytes)
    .map_err(|error| error.to_string())
}

/// The gate's judgement of one output: the claim kept and the part met, or the claim gone and
/// the loss named.
fn judge(operation: &str, report: &Report, name: &str, bytes: &[u8]) -> Result<String, String> {
    let output = Document::open(bytes.to_vec())
        .map_err(|error| format!("{operation}: {name} does not open: {error}"))?;
    let settled = report
        .accessibility
        .iter()
        .find(|settled| settled.output == name)
        .ok_or_else(|| format!("{operation}: {name} has no settlement in the report"))?;
    match (Claim::of(&output), &settled.settlement) {
        (Some(claim), Settlement::Kept(_)) => {
            let unmet = pdfua::check(&output, &claim);
            if unmet.is_empty() {
                Ok(format!("{operation}: {name} keeps {}", claim.name()))
            } else {
                Err(format!(
                    "{operation}: {name} keeps {} and does not meet it: {unmet:?}",
                    claim.name()
                ))
            }
        }
        (None, removed @ Settlement::Removed { .. }) => {
            let loss = removed.loss().unwrap_or_default();
            if loss.contains("identification removed") {
                Ok(format!("{operation}: {name}: {loss}"))
            } else {
                Err(format!(
                    "{operation}: {name}: the loss is not named: {loss:?}"
                ))
            }
        }
        (claim, settlement) => Err(format!(
            "{operation}: {name}: the third outcome — the file claims {:?} and the report says \
             {settlement:?}",
            claim.map(|claim| claim.name())
        )),
    }
}

/// `doc/todo/81` section 3's gate over both parts' fixtures.
#[test]
fn every_operation_keeps_the_claim_and_the_part_or_names_the_loss() {
    let mut failures = Vec::new();
    let mut verdicts = Vec::new();
    for part in [Part::One, Part::Two] {
        // Page 2's `/Redact` is what `redact` applies; every other operation carries it, so it is
        // tagged nowhere and the input itself fails part 1's section 7.18.1 — the gate reads the input
        // without it for every operation but redaction.
        let mut runs: Vec<(String, Job, bool, Vec<u8>)> = Vec::new();
        for (operation, plan, second) in operations() {
            let annots = if operation == "redact" { "14 0 R" } else { "" };
            // The archive meets a page of text in an unembedded font with a substitute face, and
            // a page of line art with nothing to embed: both inputs are converted.
            if operation.starts_with("archive") {
                runs.push((
                    format!("{operation} of a line"),
                    plan.clone(),
                    second,
                    drawn(part),
                ));
            }
            // A redaction keeps the claim where it takes a `Figure` whole, and takes the claim
            // where it takes part of one (A1767).
            if operation == "redact" {
                for (taken, rect) in [("whole", "10 10 190 190"), ("in part", "10 10 100 100")] {
                    let redact =
                        format!("<< /Type /Annot /Subtype /Redact /Rect [{rect}] /P 4 0 R >>");
                    runs.push((
                        format!("{operation} of a Figure taken {taken}"),
                        plan.clone(),
                        second,
                        figure_redacted(part, &redact),
                    ));
                }
            }
            // A removal is asked of the document an attachment wrote, so that it removes something.
            let input = if operation == "attachments --remove" {
                let (_, outputs) = run(
                    &claiming(part, ""),
                    &self::operation("attachments --attach"),
                    false,
                )
                .expect("it attaches");
                outputs[0].1.clone()
            } else {
                claiming(part, annots)
            };
            runs.push((operation.to_owned(), plan, second, input));
        }
        // ADR 4219's whole copy, which the viewer's save writes where an update is refused: with
        // nothing edited it changes nothing the part reads, so it keeps the claim and the part.
        let input = claiming(part, "");
        let copy = fresh_copy(&input).expect("the copy is written");
        let copy = Document::open(copy).expect("the copy opens");
        let claim = Claim::of(&copy).expect("the copy keeps the claim");
        assert_eq!(pdfua::check(&copy, &claim), Vec::new(), "fresh copy");
        for (operation, plan, second, input) in runs {
            let operation = operation.as_str();
            if !operation.starts_with("redact") {
                let read = Document::open(input.clone()).expect("the fixture opens");
                let claim = Claim::of(&read).expect("the fixture claims a part");
                assert_eq!(
                    pdfua::check(&read, &claim),
                    Vec::new(),
                    "the input meets its part"
                );
            }
            match run(&input, &plan, second) {
                Ok((report, outputs)) => {
                    // A plan that declines by name writes no file, and so no claim either.
                    if outputs.is_empty() {
                        assert!(
                            !report.refused.is_empty(),
                            "{operation}: wrote nothing and refused nothing"
                        );
                        for declined in &report.refused {
                            verdicts.push(format!(
                                "{operation}: declined: {}: {}",
                                declined.subject, declined.detail
                            ));
                        }
                    }
                    for (name, bytes) in outputs {
                        match judge(operation, &report, &name, &bytes) {
                            Ok(verdict) => verdicts.push(verdict),
                            Err(failure) => failures.push(failure),
                        }
                    }
                }
                // A refusal writes no file, so it writes no claim either.
                Err(refusal) => verdicts.push(format!("{operation}: refused: {refusal}")),
            }
        }
    }
    for verdict in &verdicts {
        eprintln!("{verdict}");
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

/// 2505-P04: ISO 32000-2 Table 43 requires `/Desc` of a file specification the `EmbeddedFiles`
/// name tree references, so a file attached without a description is described by its name, as
/// the viewer's filing does (ADR 2812).
#[test]
fn a_file_attached_without_a_description_is_described_by_its_name() {
    let plan = operations()
        .into_iter()
        .find(|(operation, ..)| *operation == "attachments --attach")
        .expect("the operation is listed")
        .1;
    let (_, outputs) = run(&claiming(Part::Two, ""), &plan, false).expect("it attaches");
    let output = Document::open(outputs[0].1.clone()).expect("it opens");
    let attachments = pdf_model::attachment::attachments(&output);
    let attached = attachments
        .iter()
        .find(|attachment| attachment.name == "note.txt")
        .expect("the file is in the tree");
    assert_eq!(attached.description.as_deref(), Some("note.txt"));
    let claim = Claim::of(&output).expect("a file filed in the tree keeps the claim");
    assert_eq!(pdfua::check(&output, &claim), Vec::new());
}

/// 2505-P05: ISO 14289-1 section 7.1 requires `dc:title`; a title removed takes the claim with it.
#[test]
fn a_removed_title_takes_the_claim_with_it() {
    let plan = operations()
        .into_iter()
        .find(|(operation, ..)| *operation == "update SetInformation Title removed")
        .expect("the operation is listed")
        .1;
    let (report, outputs) = run(&claiming(Part::One, ""), &plan, false).expect("it updates");
    let output = Document::open(outputs[0].1.clone()).expect("it opens");
    let packet = Xmp::document(&output)
        .expect("a packet")
        .expect("a readable packet");
    assert_eq!(packet.title(), None);
    assert_eq!(packet.text(PDFUAID, "part"), None);
    let loss = report.accessibility[0]
        .settlement
        .loss()
        .expect("the loss is named");
    assert!(loss.contains("dc:title was removed"), "{loss}");
}

/// Every page of `output`, each with the elements the parent tree names under its
/// `/StructParents` (ISO 32000-2 §14.7.5.4), as the object numbers of the pages those elements
/// state as their `/Pg`.
fn parent_tree_pages(output: &Document) -> Vec<Vec<u32>> {
    let catalog = output.catalog().expect("a catalog");
    let root = output.get_key(&catalog, "StructTreeRoot");
    let root = root.as_dict().expect("a structure tree root");
    let tree = output.get_key(root, "ParentTree");
    let tree = tree.as_dict().expect("a parent tree");
    Pages::new(output)
        .every()
        .into_iter()
        .map(|page| {
            let page = page.expect("a page");
            let key = page
                .dict
                .get("StructParents")
                .and_then(Object::as_integer)
                .expect("each page keeps its key");
            let entry =
                pdf_syntax::tree::lookup(tree, &pdf_syntax::tree::TreeKey::Number(key), &|value| {
                    output.resolve(value)
                })
                .expect("the key is in the parent tree");
            entry
                .as_array()
                .expect("a page's entry is an array")
                .iter()
                .filter_map(|element| {
                    output
                        .resolve(element)
                        .as_dict()
                        .and_then(|element| element.get("Pg"))
                        .and_then(Object::as_reference)
                        .map(|page| page.number)
                })
                .collect()
        })
        .collect()
}

/// 2505-P06, built: pages the update inserts carry their structure into the holder's tree — the
/// elements under the holder's root (part 2: under its one `Document`, ISO 14289-2 section
/// 8.2.5.2), each page's key renumbered into the holder's parent tree (ISO 32000-2 §14.7.5.4) — so
/// the claim stays and the part is still met (ADR 4601).
#[test]
fn inserted_pages_carry_their_structure_and_keep_the_claim() {
    for part in [Part::One, Part::Two] {
        let bytes = claiming(part, "");
        let (report, outputs) =
            run(&bytes, &operation("update InsertPages"), true).expect("it inserts");
        assert!(
            outputs[0].1.starts_with(&bytes),
            "§7.5.6: the producer's bytes are untouched underneath"
        );
        let output = kept(&report, &outputs[0].1);
        let pages: Vec<u32> = Pages::new(&output)
            .every()
            .into_iter()
            .map(|page| page.and_then(|page| page.id).expect("an object").number)
            .collect();
        assert_eq!(pages.len(), 4);
        // Every page's key names the elements drawn on that page, and on no other.
        let named = parent_tree_pages(&output);
        for (page, elements) in pages.iter().zip(&named) {
            assert_eq!(elements, &vec![*page], "{named:?}");
        }
        let top = top_level(&output);
        assert_eq!(top.len(), 1, "one Document under the root");
        // The carried pages come first, so the carried `Document` comes before the holder's two
        // elements in the logical order, inside the holder's one `Document`.
        let kids = top[0].get("K").and_then(Object::as_array).expect("kids");
        assert_eq!(kids.len(), 3);
        let first = output.resolve(&kids[0]);
        let first = first.as_dict().expect("an element");
        assert_eq!(
            first
                .get("S")
                .and_then(Object::as_name)
                .map(|name| name.as_bytes().to_vec()),
            Some(b"Document".to_vec())
        );
        assert_eq!(
            kids[1],
            Object::Reference(pdf_syntax::object::ObjectId {
                number: 8,
                generation: 0
            })
        );
    }
}

/// A replaced page's elements leave the tree with it, and the carried pages' come in, so the
/// update that replaces a page keeps the claim (ADR 4602; 2370-T06 was the replaced page's
/// elements left naming a page no tree node holds).
#[test]
fn a_replaced_page_takes_its_structure_out_and_keeps_the_claim() {
    for part in [Part::One, Part::Two] {
        let bytes = claiming(part, "");
        let (report, outputs) =
            run(&bytes, &operation("update ReplacePage"), true).expect("it replaces");
        let output = kept(&report, &outputs[0].1);
        let pages: Vec<u32> = Pages::new(&output)
            .every()
            .into_iter()
            .map(|page| page.and_then(|page| page.id).expect("an object").number)
            .collect();
        assert_eq!(pages.len(), 3);
        assert!(!pages.contains(&3), "the replaced page is out of the tree");
        let named = parent_tree_pages(&output);
        for (page, elements) in pages.iter().zip(&named) {
            assert_eq!(elements, &vec![*page], "{named:?}");
        }
        let tree = pdf_model::structure::Tree::of(&output).expect("a tree");
        for (_, child) in tree.walk(&output).items {
            if let pdf_model::structure::Child::Element(element) = child {
                assert_ne!(
                    element.get("Pg"),
                    Some(&Object::Reference(pdf_syntax::object::ObjectId {
                        number: 3,
                        generation: 0
                    })),
                    "no element names the page taken out"
                );
            }
        }
    }
}

/// A page the update deletes takes its elements out of the tree, so the claim stays (ADR 4602).
#[test]
fn a_deleted_page_takes_its_structure_out_and_keeps_the_claim() {
    for part in [Part::One, Part::Two] {
        let bytes = claiming(part, "");
        let (report, outputs) =
            run(&bytes, &operation("update DeletePage"), false).expect("it deletes");
        let output = kept(&report, &outputs[0].1);
        assert_eq!(parent_tree_pages(&output), vec![vec![4]]);
    }
}

/// A fixture whose page 1 holds a `Table` in place of its `P`, and whose page 2 holds its `P` or,
/// where `second_row_on_page_two`, the table's second row.
///
/// The table is regular (ISO 14289-2 section 8.2.5.26): its first row holds a cell spanning both
/// rows (ISO 32000-2 Table 385's `/RowSpan`) and an empty cell, its second row one cell, which the
/// span puts in the second column. Where the second row is on page 2 the spanning cell holds page
/// 1's marked content; otherwise it is empty, as veraPDF's 7.2-t15-pass-a's is, and the second row
/// holds page 1's marked content.
fn tabled(part: Part, second_row_on_page_two: bool) -> Vec<u8> {
    let spanning = if second_row_on_page_two {
        "/Pg 3 0 R /K 0 "
    } else {
        ""
    };
    let (row_page, document_kids, entries) = if second_row_on_page_two {
        ("4", "[8 0 R]", "0 [16 0 R] 1 [19 0 R]")
    } else {
        ("3", "[8 0 R 13 0 R]", "0 [19 0 R] 1 [13 0 R]")
    };
    let extra = [
        format!("<< /Type /StructElem /S /TD /P 17 0 R {spanning}/A << /O /Table /RowSpan 2 >> >>"),
        "<< /Type /StructElem /S /TR /P 8 0 R /K [16 0 R 20 0 R] >>".to_owned(),
        "<< /Type /StructElem /S /TR /P 8 0 R /K 19 0 R >>".to_owned(),
        format!("<< /Type /StructElem /S /TD /P 18 0 R /Pg {row_page} 0 R /K 0 >>"),
        "<< /Type /StructElem /S /TD /P 17 0 R >>".to_owned(),
    ];
    let bytes = build_with(part, ("", "en", "P", Marks::Text), REDACT, &extra);
    let text = String::from_utf8(bytes).expect("the fixture is text");
    let text = text
        .replacen(
            "/S /P /P 7 0 R /Pg 3 0 R /K 0 >>",
            "/S /Table /P 7 0 R /K [17 0 R 18 0 R] >>",
            1,
        )
        .replacen("/K [8 0 R 13 0 R] >>", &format!("/K {document_kids} >>"), 1)
        .replacen(
            "/Nums [0 [8 0 R] 1 [13 0 R]]",
            &format!("/Nums [{entries}]"),
            1,
        );
    with_offsets(&text)
}

/// A replaced or deleted page that held a whole table takes the table with it, the empty cell
/// that spanned its rows included, so no row span is left reaching past the rows that remain (ADR
/// 4681; veraPDF's 7.2-t15-pass-a and 8.2.5.26-t01-pass-a over `update ReplacePage` were the
/// cases).
#[test]
fn a_table_whose_page_goes_leaves_no_cell_behind() {
    for part in [Part::One, Part::Two] {
        let bytes = tabled(part, false);
        let source = Document::open(bytes.clone()).expect("it opens");
        let claim = Claim::of(&source).expect("it claims");
        assert_eq!(
            pdfua::check(&source, &claim),
            Vec::new(),
            "{}",
            claim.name()
        );
        for (name, second) in [("update ReplacePage", true), ("update DeletePage", false)] {
            let (report, outputs) = run(&bytes, &operation(name), second).expect("it updates");
            let output = kept(&report, &outputs[0].1);
            let tree = pdf_model::structure::Tree::of(&output).expect("a tree");
            let spanning = tree
                .walk(&output)
                .items
                .into_iter()
                .filter(|(_, child)| {
                    matches!(child, pdf_model::structure::Child::Element(element)
                        if element.get("A").is_some())
                })
                .count();
            assert_eq!(
                spanning,
                usize::from(second),
                "{name}: the only spanning cell left is the one carried in"
            );
        }
    }
}

/// A page that held one row of a table spanning two pages leaves a cell whose row span reaches
/// the row that went. Rewriting the producer's `/RowSpan` would state a table the producer did
/// not, so the claim goes, with the loss named (ADR 4681).
#[test]
fn a_table_cut_by_a_deleted_page_takes_the_claim() {
    for part in [Part::One, Part::Two] {
        let bytes = tabled(part, true);
        let source = Document::open(bytes.clone()).expect("it opens");
        let claim = Claim::of(&source).expect("it claims");
        assert_eq!(
            pdfua::check(&source, &claim),
            Vec::new(),
            "{}",
            claim.name()
        );
        let plan = Plan::Update(UpdatePlan {
            source: 0,
            edit: Edit::DeletePage { page: 2 },
            names: "out.pdf".parse().expect("a pattern"),
        });
        let (report, _) = run(&bytes, &Job::Seam(plan), false).expect("it deletes");
        assert!(
            matches!(settlement_of(&report, "out.pdf"), Settlement::Removed { because, .. }
                if because == &[Unshown::TableCut]),
            "{:?}",
            report.accessibility
        );
    }
}

/// Runs `plan` over two different documents, `first` as source 0 and `second` as source 1.
fn run_two(first: &[u8], second: &[u8], job: &Job) -> (Report, Outputs) {
    let Job::Seam(plan) = job else {
        panic!("two documents are run through a seam verb");
    };
    let sinks = MemorySinks::new();
    let sources = vec![Source::new(first.to_vec()), Source::new(second.to_vec())];
    let report = apply(
        plan,
        &sources,
        &sinks,
        &Policy::default(),
        &Budget::default(),
    )
    .expect("the plan runs");
    (report, sinks.into_outputs())
}

/// The plan `operations` lists under `name`.
fn operation(name: &str) -> Job {
    operations()
        .into_iter()
        .find(|(operation, ..)| *operation == name)
        .expect("the operation is listed")
        .1
}

/// The one output's claim, asserted kept and met, with the title the part requires.
fn kept(report: &Report, output: &[u8]) -> Document {
    let output = Document::open(output.to_vec()).expect("it opens");
    let claim = Claim::of(&output).expect("the output keeps the claim");
    assert_eq!(
        pdfua::check(&output, &claim),
        Vec::new(),
        "{}",
        claim.name()
    );
    assert!(
        report
            .accessibility
            .iter()
            .all(|settled| settled.settlement == Settlement::Kept(claim.clone())),
        "{:?}",
        report.accessibility
    );
    let packet = Xmp::document(&output)
        .expect("a packet")
        .expect("a readable packet");
    assert_eq!(packet.title(), Some("Two pages"));
    output
}

/// 2505-P11: a rotation, a split and a merge of conforming documents carry the source's packet,
/// so each output keeps the claim and still meets the part (ISO 14289-1 and ISO 14289-2 clause 5,
/// part 1 section 7.1's `dc:title`).
#[test]
fn split_merge_and_pages_keep_the_claim() {
    for part in [Part::One, Part::Two] {
        let input = claiming(part, "");
        for name in ["split", "pages --rotate"] {
            let (report, outputs) = run(&input, &operation(name), false).expect("it runs");
            assert!(!outputs.is_empty(), "{name}");
            for (_, bytes) in &outputs {
                kept(&report, bytes);
            }
        }
        let (report, outputs) = run(&input, &operation("merge"), true).expect("it merges");
        kept(&report, &outputs[0].1);
    }
}

/// The structure tree root's children, resolved.
fn top_level(document: &Document) -> Vec<pdf_syntax::object::Dictionary> {
    let tree = pdf_model::structure::Tree::of(document).expect("a tree");
    tree.children(document, None)
        .into_iter()
        .filter_map(|child| match child {
            pdf_model::structure::Child::Element(element) => Some(element),
            _ => None,
        })
        .collect()
}

/// 2505-P12: a merge's catalog states the first source's `/Lang`, and the second source's
/// language moves onto its own top-level element (ISO 14289-1 section 7.2, "Changes in natural
/// language shall be declared"; ISO 32000-2 §14.9.2.2). The root keeps one `Document` — part 2's
/// by ISO 14289-2 section 8.2.5.2, part 1's by ISO 32000-1:2008, 14.8.4.2's one child of the root
/// (ADR 4888) — so the second source's `Document` is a child of it.
#[test]
fn a_merge_declares_each_sources_language() {
    for part in [Part::One, Part::Two] {
        let english = fixture(part, "", "en-GB", "P");
        let german = fixture(part, "", "de-AT", "P");
        let (report, outputs) = run_two(&english, &german, &operation("merge"));
        let output = kept(&report, &outputs[0].1);
        let catalog = output.catalog().expect("a catalog");
        assert_eq!(
            output
                .get_key(&catalog, "Lang")
                .as_string()
                .map(<[u8]>::to_vec),
            Some(b"en-GB".to_vec())
        );
        let mut documents = top_level(&output);
        assert_eq!(documents.len(), 1, "one Document under the root");
        let wrapper = documents.remove(0);
        let tree = pdf_model::structure::Tree::of(&output).expect("a tree");
        documents = tree
            .children(&output, Some(&wrapper))
            .into_iter()
            .filter_map(|child| match child {
                pdf_model::structure::Child::Element(element) => Some(element),
                _ => None,
            })
            .collect();
        let languages: Vec<Option<Vec<u8>>> = documents
            .iter()
            .map(|element| {
                output
                    .get_key(element, "Lang")
                    .as_string()
                    .map(<[u8]>::to_vec)
            })
            .collect();
        assert_eq!(languages, vec![None, Some(b"de-AT".to_vec())]);
    }
}

/// 2505-P13: documents claiming different parts join into one that claims neither, and each
/// source's loss is named.
#[test]
fn a_merge_of_different_parts_claims_neither() {
    let (report, outputs) = run_two(
        &claiming(Part::One, ""),
        &claiming(Part::Two, ""),
        &operation("merge"),
    );
    let output = Document::open(outputs[0].1.clone()).expect("it opens");
    assert_eq!(Claim::of(&output), None);
    assert_eq!(report.accessibility.len(), 2);
    for settled in &report.accessibility {
        let loss = settled.settlement.loss().expect("the loss is named");
        assert!(loss.contains("do not all claim the same part"), "{loss}");
    }
}

/// 2505-P13: a strongly structured source (the generic `H`) joined to one using numbered headings
/// alone makes the document ISO 14289-1 section 7.4.4 forbids: "All documents shall be either
/// strongly or weakly structured, but not both".
#[test]
fn a_merge_of_both_kinds_of_heading_takes_the_claim() {
    let (report, outputs) = run_two(
        &fixture(Part::One, "", "en", "H"),
        &fixture(Part::One, "", "en", "H1"),
        &operation("merge"),
    );
    let output = Document::open(outputs[0].1.clone()).expect("it opens");
    assert_eq!(Claim::of(&output), None);
    let loss = report.accessibility[0]
        .settlement
        .loss()
        .expect("the loss is named");
    assert!(loss.contains("7.4.4"), "{loss}");
    let packet = Xmp::document(&output)
        .expect("a packet")
        .expect("a readable packet");
    assert_eq!(packet.title(), Some("Two pages"), "only the claim went");
}

/// 2505-P14: a page `pages --insert` places twice has marked content the tree cannot hold a second
/// time (ISO 32000-2 §14.7.5.4), so the claim goes and the loss is named.
#[test]
fn a_duplicated_page_takes_the_claim() {
    let plan = Plan::Pages(PagesPlan {
        source: 0,
        edits: vec![pdf_transform::pages::Edit::Insert {
            pages: pages("1"),
            at: 3,
        }],
        names: "out.pdf".parse().expect("a pattern"),
    });
    let (report, outputs) =
        run(&claiming(Part::One, ""), &Job::Seam(plan), false).expect("it inserts");
    let output = Document::open(outputs[0].1.clone()).expect("it opens");
    assert_eq!(Claim::of(&output), None);
    let loss = report.accessibility[0]
        .settlement
        .loss()
        .expect("the loss is named");
    assert!(loss.contains("PDF/UA-1 identification removed"), "{loss}");
    assert!(loss.contains("structure tree does not hold"), "{loss}");
}

/// 2505-P03: a file attached on a page is an annotation, filed into the structure tree in the same
/// update and described by `/Contents` (ISO 14289-1 section 7.18.1, ISO 14289-2 section 8.9.2.1), so
/// the output keeps the claim and still meets the part.
#[test]
fn a_file_attached_on_a_page_is_filed_and_keeps_the_claim() {
    for part in [Part::One, Part::Two] {
        let (report, outputs) = run(
            &claiming(part, ""),
            &operation("attachments --attach --to-page"),
            false,
        )
        .expect("it attaches");
        let output = kept(&report, &outputs[0].1);
        let page = Pages::new(&output).every().swap_remove(0);
        let annots = output.get_key(&page.expect("page 1").dict, "Annots");
        let annot = output.resolve(&annots.as_array().expect("an array")[0]);
        let annot = annot.as_dict().expect("an annotation");
        assert!(annot.get("StructParent").is_some());
        assert!(annot.get("Contents").is_some());
        assert_eq!(top_level(&output).len(), 1, "the root keeps one child");
    }
}

/// Review 2505's G5: a conversion whose every rewrite is neutral to ISO 14289 keeps the claim.
/// The line-art fixture asks each target for its identification, an output intent for its
/// `DeviceGray` and, at PDF/A-2, the extension schema describing `pdfuaid` (ISO 19005-2 section
/// 6.6.2.3.2); none of them reads what ISO 14289 reads.
#[test]
fn an_archive_whose_every_rewrite_is_neutral_keeps_the_claim() {
    for (part, targets) in [
        (Part::One, vec!["archive 2b", "archive 2u", "archive 2a"]),
        (Part::Two, vec!["archive 4"]),
    ] {
        let input = drawn(part);
        for name in targets {
            let (report, outputs) = run(&input, &operation(name), false).expect("it runs");
            assert_eq!(outputs.len(), 1, "{name}: {:?}", report.refused);
            if let Some(directory) = std::env::var_os("PDF_UA_ARCHIVE_ARTIFACTS") {
                let path = Path::new(&directory).join(format!("line-{name}.pdf"));
                std::fs::write(path, &outputs[0].1).expect("the artifact is written");
            }
            let output = kept(&report, &outputs[0].1);
            let packet = Xmp::document(&output)
                .expect("a packet")
                .expect("a readable packet");
            assert!(
                packet
                    .text("http://www.aiim.org/pdfa/ns/id/", "part")
                    .is_some(),
                "{name}: the conversion states its own identification beside the claim"
            );
        }
    }
}

/// 2505-P09's second half: the claim is never carried into an output that does not meet the part.
/// The line-art fixture with `/DisplayDocTitle` stated as `null`, which ISO 32000-2 §7.3.9 makes
/// the entry absent, fails part 1 section 7.1; the archive's rewrites are neutral to the part, so
/// the output would fail it the same way, and the claim goes with the reason named.
#[test]
fn an_archive_of_a_document_that_does_not_meet_its_part_takes_the_claim() {
    let input = String::from_utf8(drawn(Part::One))
        .expect("the fixture is text")
        .replacen("/DisplayDocTitle true", "/DisplayDocTitle null", 1)
        .into_bytes();
    let read = Document::open(input.clone()).expect("it opens");
    let claim = Claim::of(&read).expect("it claims part 1");
    assert_ne!(pdfua::check(&read, &claim), Vec::new());
    let (report, outputs) = run(&input, &operation("archive 2b"), false).expect("it runs");
    assert_eq!(outputs.len(), 1, "{:?}", report.refused);
    let output = Document::open(outputs[0].1.clone()).expect("it opens");
    assert_eq!(Claim::of(&output), None);
    let Settlement::Removed { because, .. } = &report.accessibility[0].settlement else {
        panic!("{:?}", report.accessibility);
    };
    assert_eq!(because, &[Unshown::PartNotMet]);
}

/// ISO 14289-1 section 6.1: a part 1 file's version "may be any value from 1.0 to 1.7", and
/// ISO 19005-4 asks for a PDF 2.0 header, so PDF/A-4 takes a part 1 claim with it, named.
#[test]
fn an_archive_to_pdf_a_4_takes_a_part_one_claim() {
    let (report, outputs) =
        run(&drawn(Part::One), &operation("archive 4"), false).expect("it runs");
    assert_eq!(outputs.len(), 1, "{:?}", report.refused);
    let output = Document::open(outputs[0].1.clone()).expect("it opens");
    assert_eq!(Claim::of(&output), None);
    let Settlement::Removed { because, .. } = &report.accessibility[0].settlement else {
        panic!("{:?}", report.accessibility);
    };
    assert!(
        because.iter().any(|reason| matches!(
            reason,
            Unshown::ArchivalRewrite {
                rewrite: "file-header",
                ..
            }
        )),
        "{because:?}"
    );
}

/// The mirror at part 2: ISO/TS 32005 5.1, which ISO 14289-2 section 6.2 requires, has a
/// conforming file versioned as PDF 2.0 in its header or its catalog, and PDF/A-2 writes the
/// source's 2.0 as 1.7 (`doc/adr/4774`), so the claim goes, named by the header's rewrite.
#[test]
fn an_archive_to_pdf_a_2_takes_a_part_two_claim() {
    for name in ["archive 2b", "archive 2u"] {
        let (report, outputs) = run(&drawn(Part::Two), &operation(name), false).expect("it runs");
        assert_eq!(outputs.len(), 1, "{name}: {:?}", report.refused);
        assert!(outputs[0].1.starts_with(b"%PDF-1.7"), "{name}");
        let output = Document::open(outputs[0].1.clone()).expect("it opens");
        assert_eq!(Claim::of(&output), None, "{name}");
        let Settlement::Removed { because, .. } = &report.accessibility[0].settlement else {
            panic!("{name}: {:?}", report.accessibility);
        };
        assert!(
            because.iter().any(|reason| matches!(
                reason,
                Unshown::ArchivalRewrite {
                    rewrite: "file-header",
                    ..
                }
            )),
            "{name}: {because:?}"
        );
    }
}

/// Each page of `bytes`, its content stream decoded.
fn page_contents(bytes: &[u8]) -> Vec<String> {
    let document = Document::open(bytes.to_vec()).expect("the output opens");
    let pages = Pages::new(&document);
    (0..pages.len())
        .map(|index| {
            let page = pages.get(index).expect("a page");
            let contents = document.get_key(&page.dict, "Contents");
            let stream = contents.as_stream().cloned().expect("a content stream");
            let data = document
                .decoded_stream_data(&stream)
                .expect("the content decodes");
            String::from_utf8_lossy(&data).into_owned()
        })
        .collect()
}

/// The redaction of `input`, whose one output is answered with the report.
fn redacted(input: &[u8]) -> (Report, Vec<u8>) {
    let (report, outputs) = run(input, &operation("redact"), false).expect("redaction runs");
    assert!(report.refused.is_empty(), "{:?}", report.refused);
    let (_, bytes) = outputs.into_iter().next().expect("one output");
    (report, bytes)
}

/// [`drawn`]'s two Figures, page 2's with the `/Redact` annotation `redact`.
fn figure_redacted(part: Part, redact: &str) -> Vec<u8> {
    build_with(part, ("14 0 R", "en", "Figure", Marks::Line), redact, &[])
}

/// A1767 and 2505-P08: a region holding every mark of page 2's `Figure` — the line from (20, 20) to
/// (180, 180) — takes the element with its content. Its sequence is written again as an artifact
/// (ISO 14289-2 section 8.9.2.4.17 NOTE 1), the `Document` keeps page 1's `Figure` alone, and the
/// parent tree's entry for page 2 names nothing (ISO 32000-2 §14.7.5.4, §7.3.10), so the output
/// keeps the claim and meets the part.
#[test]
fn a_figure_the_redaction_takes_whole_is_pruned_and_the_claim_kept() {
    for part in [Part::One, Part::Two] {
        let input = figure_redacted(
            part,
            "<< /Type /Annot /Subtype /Redact /Rect [10 10 190 190] /P 4 0 R >>",
        );
        let (report, bytes) = redacted(&input);
        let output = kept(&report, &bytes);
        let contents = page_contents(&bytes);
        let page_two = contents.get(1).expect("page 2");
        assert!(!page_two.contains("MCID"), "{page_two}");
        assert!(page_two.contains("/Artifact"), "{page_two}");
        let tree = pdf_model::structure::Tree::of(&output).expect("a tree");
        let document_element = top_level(&output).into_iter().next().expect("a Document");
        let figures: Vec<_> = tree
            .children(&output, Some(&document_element))
            .into_iter()
            .filter(|child| matches!(child, pdf_model::structure::Child::Element(_)))
            .collect();
        assert_eq!(figures.len(), 1, "page 2's Figure is pruned");
        let root = output
            .catalog()
            .ok()
            .and_then(|catalog| {
                output
                    .get_key(&catalog, "StructTreeRoot")
                    .as_dict()
                    .cloned()
            })
            .expect("a root");
        let parents = output.get_key(&root, "ParentTree");
        let nums = output
            .get_key(parents.as_dict().expect("a parent tree"), "Nums")
            .as_array()
            .map(<[_]>::to_vec)
            .expect("the parent tree's pairs");
        let entry = nums
            .get(3)
            .map(|entry| output.resolve(entry))
            .expect("key 1");
        let names_element = entry.as_array().is_some_and(|array| {
            array
                .iter()
                .any(|item| output.resolve(item).as_dict().is_some())
        });
        assert!(!names_element, "key 1 names nothing: {entry:?}");
    }
}

/// A1767 and 2505-P08: a region holding half of page 2's line takes part of what the `Figure`
/// shows. Its `/Alt` described the removed half too, so it goes, and with it the claim, named:
/// ISO 14289-1 section 7.3, "Figure tags shall include an alternative representation or
/// replacement text".
#[test]
fn a_figure_the_redaction_takes_in_part_loses_its_description_and_the_claim() {
    for part in [Part::One, Part::Two] {
        let input = figure_redacted(
            part,
            "<< /Type /Annot /Subtype /Redact /Rect [10 10 100 100] /P 4 0 R >>",
        );
        let (report, bytes) = redacted(&input);
        let output = Document::open(bytes.clone()).expect("it opens");
        assert_eq!(Claim::of(&output), None, "the identification is removed");
        let settled = report.accessibility.first().expect("a settlement");
        assert!(
            matches!(&settled.settlement, Settlement::Removed { because, .. }
                if because == &vec![Unshown::FigureUndescribed]),
            "{:?}",
            settled.settlement
        );
        let loss = settled.settlement.loss().expect("a named loss");
        assert!(loss.contains("ISO 14289-1 7.3"), "{loss}");
        let document_element = top_level(&output).into_iter().next().expect("a Document");
        let tree = pdf_model::structure::Tree::of(&output).expect("a tree");
        let figures: Vec<_> = tree
            .children(&output, Some(&document_element))
            .into_iter()
            .filter_map(|child| match child {
                pdf_model::structure::Child::Element(element) => Some(element),
                _ => None,
            })
            .collect();
        assert_eq!(figures.len(), 2, "both Figures stay");
        let undescribed = figures
            .iter()
            .filter(|figure| figure.get("Alt").is_none())
            .count();
        assert_eq!(undescribed, 1, "page 2's Figure has no /Alt");
    }
}

/// 2505-P07: Table 195's `/RO`, drawn over the emptied region, is the redaction's own mark, and
/// ISO 14289-2 section 8.9.2.4.17 NOTE 1 says the artifact subtype `Redaction` applies "to
/// redactions themselves (e.g. black boxes resulting from the application of redaction annotations
/// to the document)". A part 2 file draws it as an artifact of that subtype (ISO 32000-2 Table 363,
/// "PDF 2.0"), a part 1 file as an artifact with no property list, and both keep the claim.
#[test]
fn the_overlay_a_redaction_draws_is_an_artifact() {
    let overlay = "0 g 0 0 105 30 re f";
    let form = format!(
        "<< /Type /XObject /Subtype /Form /BBox [0 0 105 30] /Length {} >>\nstream\n{overlay}\n\
         endstream",
        overlay.len()
    );
    for (part, opens) in [
        (Part::One, "/Artifact BMC"),
        (
            Part::Two,
            "/Artifact <</Type /Pagination /Subtype /Redaction>> BDC",
        ),
    ] {
        let input = build_with(
            part,
            ("14 0 R", "en", "P", Marks::Text),
            "<< /Type /Annot /Subtype /Redact /Rect [15 90 120 120] /RO 16 0 R /P 4 0 R >>",
            std::slice::from_ref(&form),
        );
        let (report, bytes) = redacted(&input);
        let contents = page_contents(&bytes);
        let page_two = contents.get(1).expect("page 2");
        let drawn = page_two.find(" Do ").expect("the overlay is drawn");
        let opened = page_two.rfind(opens).expect("an artifact opens before it");
        assert!(opened < drawn, "{page_two}");
        assert!(
            page_two
                .get(drawn..)
                .is_some_and(|rest| rest.contains("EMC")),
            "{page_two}"
        );
        kept(&report, &bytes);
    }
}

/// A part 1 fixture whose page 1 holds an `H1` and page 2 an `H2`: a sequence ISO 14289-1 section
/// 7.4.2 allows ("If any heading tags are used, H1 shall be the first"), and which a piece made of
/// page 2 alone does not keep. Same length as the `H1` it replaces, so the offsets stand.
fn chapter_and_section() -> Vec<u8> {
    let bytes = fixture(Part::One, "", "en", "H1");
    let text = String::from_utf8(bytes).expect("the fixture is text");
    text.replacen("/S /H1 /P 7 0 R /Pg 4 0 R", "/S /H2 /P 7 0 R /Pg 4 0 R", 1)
        .into_bytes()
}

/// A fixture edited in place, its cross-reference table rewritten for the objects' new offsets.
fn with_offsets(text: &str) -> Vec<u8> {
    let body = text.split("xref\n").next().expect("a body");
    let mut offsets = Vec::new();
    for number in 1_usize.. {
        let marker = format!("\n{number} 0 obj\n");
        let Some(at) = body.find(&marker) else {
            break;
        };
        offsets.push(at.saturating_add(1));
    }
    let mut out = body.to_owned();
    let _ = write!(
        out,
        "xref\n0 {}\n0000000000 65535 f \n",
        offsets.len().saturating_add(1)
    );
    for offset in &offsets {
        let _ = writeln!(out, "{offset:010} 00000 n ");
    }
    let _ = write!(
        out,
        "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{}\n%%EOF\n",
        offsets.len().saturating_add(1),
        body.len()
    );
    out.into_bytes()
}

/// The settlement the report gives `name`.
fn settlement_of<'r>(report: &'r Report, name: &str) -> &'r Settlement {
    &report
        .accessibility
        .iter()
        .find(|settled| settled.output == name)
        .expect("the output is settled")
        .settlement
}

/// ISO 14289-1 section 7.4.2 over a split: the piece holding page 1 starts at `H1` and keeps the
/// claim; the piece holding page 2 alone starts at `H2`, which the clause forbids — "If any
/// heading tags are used, H1 shall be the first" — so it drops the identification and names why.
#[test]
fn a_piece_that_starts_below_h1_takes_the_claim() {
    let input = chapter_and_section();
    let read = Document::open(input.clone()).expect("it opens");
    let claim = Claim::of(&read).expect("a claim");
    assert_eq!(pdfua::check(&read, &claim), Vec::new(), "H1 H2 is allowed");
    let (report, mut outputs) = run(&input, &operation("split"), false).expect("it splits");
    // The pieces are written in parallel, so the sinks receive them in no fixed order.
    outputs.sort_by(|(a, _), (b, _)| a.cmp(b));
    let names: Vec<&str> = outputs.iter().map(|(name, _)| name.as_str()).collect();
    assert_eq!(names, ["piece-1.pdf", "piece-2.pdf"]);
    assert!(matches!(
        settlement_of(&report, "piece-1.pdf"),
        Settlement::Kept(_)
    ));
    let second = settlement_of(&report, "piece-2.pdf");
    assert!(
        matches!(second, Settlement::Removed { because, .. } if because == &[Unshown::HeadingSequence]),
        "{second:?}"
    );
    let piece = Document::open(outputs[1].1.clone()).expect("it opens");
    assert!(Claim::of(&piece).is_none(), "the identification is gone");
    // The same sequence, read by the check: a document starting at H2 does not meet part 1.
    let starts_low = String::from_utf8(chapter_and_section())
        .expect("text")
        .replacen("/S /H1 /P 7 0 R /Pg 3 0 R", "/S /H2 /P 7 0 R /Pg 3 0 R", 1)
        .into_bytes();
    let low = Document::open(starts_low).expect("it opens");
    assert_eq!(
        pdfua::check(&low, &claim),
        vec![pdfua::Unmet::HeadingSequence]
    );
}

/// The same for a merge of a page range: page 2 alone carries an `H2` first.
#[test]
fn pages_merged_from_inside_a_chapter_take_the_claim() {
    let plan = Plan::Merge(MergePlan {
        inputs: vec![Input {
            source: 0,
            pages: pages("2"),
        }],
        collate: false,
        information: Vec::new(),
        names: "out.pdf".parse().expect("a pattern"),
    });
    let (report, outputs) =
        run(&chapter_and_section(), &Job::Seam(plan), false).expect("it merges");
    let settled = settlement_of(&report, &outputs[0].0);
    assert!(
        matches!(settled, Settlement::Removed { because, .. } if because.contains(&Unshown::HeadingSequence)),
        "{settled:?}"
    );
    // Both pages, in order, keep it.
    let (report, outputs) =
        run(&chapter_and_section(), &operation("merge"), true).expect("it merges");
    assert!(
        matches!(settlement_of(&report, &outputs[0].0), Settlement::Kept(_)),
        "H1 H2 H1 H2 is allowed"
    );
}

/// ISO 32000-2 §7.3.10 makes an indirect reference equivalent to the object it names, so a
/// `/MarkInfo` whose `/Marked` is `16 0 R` naming `true` is marked, and a split, a rotation and a
/// merge carry it as marked (Table 353).
#[test]
fn an_indirect_marked_flag_is_carried() {
    let bytes = build_with(
        Part::One,
        ("", "en", "P", Marks::Text),
        REDACT,
        &["true".to_owned()],
    );
    let text = String::from_utf8(bytes).expect("text");
    let input = text
        .replacen(
            "/MarkInfo << /Marked true >>",
            "/MarkInfo <</Marked 16 0 R>>",
            1,
        )
        .into_bytes();
    for (name, second) in [("split", false), ("pages --rotate", false), ("merge", true)] {
        let (report, outputs) = run(&input, &operation(name), second).expect("it runs");
        for (_, bytes) in &outputs {
            kept(&report, bytes);
        }
    }
}

/// One page drawing a form `XObject` whose own content holds the page's one marked-content
/// sequence, so the form states Table 359's `/StructParents` and the parent tree's entry for it
/// is the array that sequence's `/MCID` indexes (ISO 32000-2 §14.7.5.4).
fn drawn_through_a_form() -> Vec<u8> {
    let packet = "<?xpacket begin=\"\u{feff}\" id=\"W5M0MpCehiHzreSzNTczkc9d\"?>\
<x:xmpmeta xmlns:x=\"adobe:ns:meta/\"><rdf:RDF xmlns:rdf=\"http://www.w3.org/1999/02/22-rdf-syntax-ns#\">\
<rdf:Description rdf:about=\"\" xmlns:dc=\"http://purl.org/dc/elements/1.1/\" \
xmlns:pdfuaid=\"http://www.aiim.org/pdfua/ns/id/\">\
<dc:title><rdf:Alt><rdf:li xml:lang=\"x-default\">Two pages</rdf:li></rdf:Alt></dc:title>\
<pdfuaid:part>1</pdfuaid:part></rdf:Description></rdf:RDF></x:xmpmeta><?xpacket end=\"w\"?>";
    // Mode 3 for the reason `build_with` gives.
    let form = "/P <</MCID 0>> BDC BT 3 Tr /F1 12 Tf 20 100 Td (One) Tj ET EMC";
    let page = "q /Fm0 Do Q";
    let objects = [
        "<< /Type /Catalog /Pages 2 0 R /Metadata 4 0 R /StructTreeRoot 5 0 R /MarkInfo << \
         /Marked true >> /Lang (en) /ViewerPreferences << /DisplayDocTitle true >> >>"
            .to_owned(),
        "<< /Type /Pages /Kids [3 0 R] /Count 1 >>".to_owned(),
        "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 200 200] /Resources << /XObject << /Fm0 \
         8 0 R >> >> /Contents 9 0 R >>"
            .to_owned(),
        format!(
            "<< /Type /Metadata /Subtype /XML /Length {} >>\nstream\n{packet}\nendstream",
            packet.len()
        ),
        "<< /Type /StructTreeRoot /K 6 0 R /ParentTree 10 0 R /ParentTreeNextKey 1 >>".to_owned(),
        "<< /Type /StructElem /S /Document /P 5 0 R /K 7 0 R >>".to_owned(),
        "<< /Type /StructElem /S /P /P 6 0 R /Pg 3 0 R /K << /Type /MCR /MCID 0 /Stm 8 0 R >> >>"
            .to_owned(),
        format!(
            "<< /Type /XObject /Subtype /Form /BBox [0 0 200 200] /Resources << /Font << /F1 11 0 \
             R >> >> /StructParents 0 /Length {} >>\nstream\n{form}\nendstream",
            form.len()
        ),
        format!("<< /Length {} >>\nstream\n{page}\nendstream", page.len()),
        "<< /Nums [0 [7 0 R]] >>".to_owned(),
        "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>".to_owned(),
    ];
    let mut out = String::from("%PDF-1.7\n");
    let mut offsets = Vec::new();
    for (index, body) in objects.iter().enumerate() {
        offsets.push(out.len());
        let _ = write!(out, "{} 0 obj\n{body}\nendobj\n", index.saturating_add(1));
    }
    let xref = out.len();
    let _ = write!(
        out,
        "xref\n0 {}\n0000000000 65535 f \n",
        objects.len().saturating_add(1)
    );
    for offset in &offsets {
        let _ = writeln!(out, "{offset:010} 00000 n ");
    }
    let _ = write!(
        out,
        "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n",
        objects.len().saturating_add(1)
    );
    out.into_bytes()
}

/// The structure element the output's parent tree gives the form `XObject` page 1 draws, at
/// marked-content identifier 0: its `/StructParents` restated, and the array under the new key
/// naming the carried element (ISO 32000-2 §14.7.5.4).
fn form_content_parent(output: &Document) -> Option<Vec<u8>> {
    let page = Pages::new(output).every().into_iter().next()??;
    let resources = output.get_key(&page.dict, "Resources");
    let xobjects = output.get_key(resources.as_dict()?, "XObject");
    let form = output.get_key(xobjects.as_dict()?, "Fm0");
    let key = match &form {
        Object::Stream(stream) => stream.dict.get("StructParents")?.as_integer()?,
        _ => return None,
    };
    let catalog = output.catalog().ok()?;
    let root = output.get_key(&catalog, "StructTreeRoot");
    let tree = output.get_key(root.as_dict()?, "ParentTree");
    let nums = output.get_key(tree.as_dict()?, "Nums");
    let nums = nums.as_array()?;
    let at = nums
        .chunks(2)
        .find(|pair| pair.first().and_then(Object::as_integer) == Some(key))?;
    let array = output.resolve(at.get(1)?);
    let element = output.resolve(array.as_array()?.first()?);
    let kind = output.get_key(element.as_dict()?, "S");
    kind.as_name().map(|name| name.as_bytes().to_vec())
}

/// A form `XObject`'s `/StructParents` is restated in a split's, a rotation's and a merge's own
/// parent tree, so the marked content inside it is still a content item of the element that
/// held it (ISO 32000-2 §14.7.5.4; ISO 14289-1 section 7.1's "tagged as real content").
#[test]
fn a_form_xobjects_marked_content_keeps_its_element() {
    let input = drawn_through_a_form();
    let read = Document::open(input.clone()).expect("it opens");
    assert_eq!(
        form_content_parent(&read),
        Some(b"P".to_vec()),
        "the fixture"
    );
    for (name, second) in [("split", false), ("pages --rotate", false), ("merge", true)] {
        let (_, outputs) = run(&input, &operation(name), second).expect("it runs");
        let output = Document::open(outputs[0].1.clone()).expect("it opens");
        assert_eq!(form_content_parent(&output), Some(b"P".to_vec()), "{name}");
    }
}

/// ISO 14289-1 section 7.18.1 asks an annotation without `/Contents` for "an alternative
/// description as required in ISO 32000-1:2008, 14.9.3", and §14.9.3 names a field's `/TU` as its
/// alternative name: a widget whose field states one is described.
#[test]
fn a_widget_is_described_by_its_fields_alternative_name() {
    let widget = |tu: &str| {
        build_with(
            Part::One,
            ("16 0 R", "en", "P", Marks::Text),
            REDACT,
            &[
                format!(
                    "<< /Type /Annot /Subtype /Widget /FT /Tx /T (name) {tu}/Rect [10 10 90 30] \
                     /P 4 0 R /StructParent 2 >>"
                ),
                "<< /Type /StructElem /S /Form /P 7 0 R /Pg 4 0 R /K << /Type /OBJR /Obj 16 0 \
                 R >> >>"
                    .to_owned(),
            ],
        )
    };
    let wire = |bytes: Vec<u8>| {
        let text = String::from_utf8(bytes).expect("text");
        with_offsets(
            &text
                .replacen("/K [8 0 R 13 0 R]", "/K [8 0 R 13 0 R 17 0 R]", 1)
                .replacen("/ParentTreeNextKey 2", "/ParentTreeNextKey 3", 1)
                .replacen(
                    "/Nums [0 [8 0 R] 1 [13 0 R]]",
                    "/Nums [0 [8 0 R] 1 [13 0 R] 2 17 0 R]",
                    1,
                ),
        )
    };
    for (tu, described) in [("/TU (Your name) ", true), ("", false)] {
        let document = Document::open(wire(widget(tu))).expect("it opens");
        let claim = Claim::of(&document).expect("a claim");
        let unmet = pdfua::check(&document, &claim);
        assert_eq!(
            !unmet.contains(&pdfua::Unmet::AnnotationUndescribed { page: 2 }),
            described,
            "{tu:?}: {unmet:?}"
        );
    }
}

/// ISO 14289-1 section 7.2: the natural language of text "shall be determined". Where the catalog
/// states no `/Lang`, a title the update writes as `x-default` and the `/Contents` of an annotation
/// the attachment adds are text whose language nothing determines, so each output drops the
/// identification and names that; with a `/Lang` both keep it.
#[test]
fn text_written_with_no_language_takes_the_claim() {
    for (lang, keeps) in [("", false), ("en", true)] {
        let input = fixture(Part::One, "", lang, "P");
        for name in [
            "update SetInformation Title",
            "attachments --attach --to-page",
        ] {
            let (report, outputs) = run(&input, &operation(name), false).expect("it runs");
            let settled = settlement_of(&report, &outputs[0].0);
            if keeps {
                assert!(
                    matches!(settled, Settlement::Kept(_)),
                    "{name}: {settled:?}"
                );
            } else {
                assert!(
                    matches!(settled, Settlement::Removed { because, .. }
                        if because == &[Unshown::LanguageUndetermined]),
                    "{name}: {settled:?}"
                );
            }
        }
    }
}

/// ADR 4603: the language a person states for what they wrote is written where the part reads
/// it — beside `x-default` in the packet's `dc:title` (ISO 16684-1 section 8.2.2.4), as the `/Lang`
/// of the element an annotation is filed under (ISO 32000-2 §14.9.2.2) — so where the catalog
/// states no `/Lang` both outputs keep the claim. A tag that is not BCP 47's shape is refused.
#[test]
fn a_language_the_person_states_keeps_the_claim() {
    let input = fixture(Part::One, "", "", "P");
    let names = || "out.pdf".parse().expect("a pattern");
    let title = |language: &str| {
        Plan::Update(UpdatePlan {
            source: 0,
            edit: Edit::SetInformationIn {
                entries: vec![InfoEntry {
                    key: "Title".to_owned(),
                    value: Some("Zwei Seiten".to_owned()),
                }],
                language: language.to_owned(),
            },
            names: names(),
        })
    };
    let attach = |language: &str| {
        Plan::Attachments(AttachmentsPlan {
            source: 0,
            action: Action::Attach {
                payload: Payload::new(b"eine Notiz".to_vec()),
                name: "notiz.txt".to_owned(),
                description: Some("Eine Notiz".to_owned()),
                date: None,
                names: names(),
                on_page: Some(OnPage {
                    page: 1,
                    rect: None,
                    icon: None,
                    language: Some(language.to_owned()),
                }),
            },
        })
    };

    let (report, outputs) =
        run(&input, &Job::Seam(title("de-AT")), false).expect("it sets the title");
    assert!(matches!(
        settlement_of(&report, &outputs[0].0),
        Settlement::Kept(_)
    ));
    let output = Document::open(outputs[0].1.clone()).expect("it opens");
    let packet = Xmp::document(&output)
        .expect("a packet")
        .expect("a readable packet");
    assert_eq!(
        packet.text_in(pdf_model::xmp::DC, "title", "de-AT"),
        Some("Zwei Seiten")
    );
    assert_eq!(packet.title(), Some("Zwei Seiten"));

    let (report, outputs) = run(&input, &Job::Seam(attach("de")), false).expect("it attaches");
    assert!(matches!(
        settlement_of(&report, &outputs[0].0),
        Settlement::Kept(_)
    ));
    let output = Document::open(outputs[0].1.clone()).expect("it opens");
    let annotation = Pages::new(&output)
        .get(0)
        .expect("a page")
        .dict
        .get("Annots")
        .map(|annots| output.resolve(annots))
        .and_then(|annots| annots.as_array().and_then(|annots| annots.first().cloned()))
        .and_then(|annotation| annotation.as_reference())
        .expect("the annotation");
    let key = output
        .get_key_of(annotation, "StructParent")
        .and_then(|key| key.as_integer())
        .expect("filed");
    let catalog = output.catalog().expect("a catalog");
    let root = output.get_key(&catalog, "StructTreeRoot");
    let tree = output.get_key(root.as_dict().expect("a root"), "ParentTree");
    let element = pdf_syntax::tree::lookup(
        tree.as_dict().expect("a parent tree"),
        &pdf_syntax::tree::TreeKey::Number(key),
        &|value| output.resolve(value),
    )
    .expect("the element");
    assert_eq!(
        element.as_dict().and_then(|element| element.get("Lang")),
        Some(&Object::String(b"de".to_vec().into()))
    );

    for plan in [title("not a tag"), attach("en_US")] {
        assert!(matches!(
            run(&input, &Job::Seam(plan), false),
            Err(Refusal::Pattern(_))
        ));
    }
}

/// The environment variable, and the `tools/places.sh` name, of the PDF/UA samples' directory: the
/// PDF Association's reference suite, its techniques for accessible PDF, and the veraPDF corpus's
/// two PDF/UA directories, each under its own licence and none of it committed.
const SAMPLES_VARIABLE: &str = "PDF_UA_SAMPLES";

/// `tools/places.sh`, which derives the samples' place where the environment names none.
#[cfg(unix)]
const PLACES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../tools/places.sh");

/// The samples' directory, or `None` where this machine has none. A value the environment set is
/// taken as it stands, and an empty one counts as unset, as `tools/places.sh`'s `:=` counts it.
fn samples() -> Option<PathBuf> {
    let directory = std::env::var_os(SAMPLES_VARIABLE)
        .filter(|set| !set.is_empty())
        .map(PathBuf::from)
        .or_else(samples_from_places)?;
    directory.is_dir().then_some(directory)
}

/// The place `tools/places.sh` derives, so that the gate and the tools agree on it without a second
/// copy of its default (ADR 2656). A failure to answer is a broken `places.sh`, and it is loud.
#[cfg(unix)]
#[expect(
    clippy::unnecessary_wraps,
    reason = "one signature for both platforms, and the other half answers None"
)]
fn samples_from_places() -> Option<PathBuf> {
    let answered = Command::new("bash")
        .arg("-c")
        .arg(format!(". \"$1\" && printf %s \"${SAMPLES_VARIABLE}\""))
        .arg("places")
        .arg(PLACES)
        .output()
        .expect("bash reads tools/places.sh");
    assert!(
        answered.status.success(),
        "tools/places.sh did not answer: {}",
        String::from_utf8_lossy(&answered.stderr)
    );
    Some(PathBuf::from(
        String::from_utf8_lossy(&answered.stdout).into_owned(),
    ))
}

/// Off Unix only a directory the environment names is read (the reason is
/// `crates/pdf-sandbox/tests/t88_conformance.rs`'s).
#[cfg(not(unix))]
fn samples_from_places() -> Option<PathBuf> {
    None
}

/// Fails the walk if this build cannot reach the sandboxed image decoder (trap 10): the archive's
/// conversions and the optimiser's image pass read every image a sample holds, and without the
/// worker a CCITT, JBIG2 or JPEG 2000 image would be judged undrawn.
fn require_the_sandbox() {
    if let Err(error) = pdf_model::image::sandboxed_decoder() {
        panic!("the sandboxed image decoder is not available: {error}");
    }
}

/// Every `.pdf` under `directory`, in path order, a repository's `.git` left out.
fn pdf_files(directory: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(directory) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            if path.file_name().is_none_or(|name| name != ".git") {
                pdf_files(&path, out);
            }
        } else if path
            .extension()
            .is_some_and(|extension| extension.eq_ignore_ascii_case("pdf"))
        {
            out.push(path);
        }
    }
}

/// veraPDF's `--flavour` word for a part of ISO 14289.
fn flavour(part: u32) -> &'static str {
    if part == 2 { "ua2" } else { "ua1" }
}

/// What veraPDF said of each file it was given at `flavour`: the identifiers of the rules it
/// failed, empty where it passed the file. A file absent from the map is one veraPDF did not
/// answer for, which the caller names as such. `None` is veraPDF not being on this machine.
///
/// veraPDF is evidence about this tree's reading, never the definition of a part (`CLAUDE.md`
/// principle 5): where it and `pdfua::check` disagree, the clause decides, and the verdict is
/// written beside the gate.
fn verapdf(flavour: &str, files: &[PathBuf]) -> Option<BTreeMap<PathBuf, Vec<String>>> {
    let mut answered = BTreeMap::new();
    // One process per few hundred files: its start costs seconds, and a command line has a length.
    // Each of veraPDF's worker JVMs takes a quarter of the machine's memory as its heap ceiling
    // unless told otherwise, and four of them on the corpus's larger files passed the walk's
    // 6 GiB tree bound on their own; three of a gigabyte each leave the walk its room. The bound is
    // `JAVA_TOOL_OPTIONS`, which every JVM reads, the workers veraPDF starts included; a caller's
    // own stands.
    let java = std::env::var("JAVA_TOOL_OPTIONS").unwrap_or_else(|_| "-Xmx1g".to_owned());
    for chunk in files.chunks(200) {
        let done = Command::new("verapdf")
            .env("JAVA_TOOL_OPTIONS", &java)
            .args(["--flavour", flavour, "--format", "text", "--verbose"])
            .args(["--processes", "3"])
            .args(chunk)
            .output()
            .ok()?;
        let text = String::from_utf8_lossy(&done.stdout);
        let mut current: Option<PathBuf> = None;
        for line in text.lines() {
            if let Some(rule) = line.strip_prefix("  FAIL ") {
                if let Some(file) = &current {
                    answered
                        .entry(file.clone())
                        .or_insert_with(Vec::new)
                        .push(rule.trim().to_owned());
                }
            } else if let Some(rest) = line
                .strip_prefix("PASS ")
                .or_else(|| line.strip_prefix("FAIL "))
            {
                let path = rest.rsplit_once(' ').map_or(rest, |(path, _)| path);
                let path = PathBuf::from(path);
                answered.entry(path.clone()).or_insert_with(Vec::new);
                current = Some(path);
            }
        }
    }
    Some(answered)
}

/// The three outcomes `doc/todo/81` section 3 names, counted for one operation, and the refusals,
/// which write no file and so no claim.
#[derive(Default)]
struct Outcomes {
    /// (a): the claim kept, and both readers find the part met.
    kept: usize,
    /// (b): the claim removed, and the loss named.
    named: usize,
    /// No file written: each reason given, with the inputs it was given for.
    refused: BTreeMap<String, Vec<String>>,
    /// (c): anything else, each with what it was.
    third: Vec<String>,
}

/// What one operation did with one input, before veraPDF reads what was kept.
enum Seen {
    /// A refusal, which writes no file and so no claim, and what it said.
    Refused(String, String),
    /// (b): the identification removed and the loss named.
    Named,
    /// (c), as it was found.
    Third(String),
    /// An output keeping its claim that our reading finds meeting the part: the part, what it was
    /// made from, and the file it was written to for veraPDF — written as it is judged, so that
    /// the walk holds no output's bytes past its own operation.
    Kept(u32, String, PathBuf),
}

/// `doc/todo/81` section 4 step 2: the gate over the PDF/UA corpus.
///
/// Each input that `pdfua::check` and veraPDF both read as meeting the part it claims goes through
/// every operation the fixture gate lists, and each output is classified as section 3 asks: (a) it
/// keeps the identification and both readers find the part met, (b) it drops the identification
/// and the report names the loss, or (c) anything else, which fails. Where the two readers disagree
/// about an input, the disagreement is printed for a verdict from the clause, and the input is not
/// walked: what neither reading agrees meets the part is not a witness of keeping it.
///
/// `tools/state.sh writer` runs it (`doc/todo/02` section 2); it names what it lacks and passes where
/// the samples or veraPDF are not on the machine.
#[test]
#[ignore = "needs the PDF/UA samples tools/places.sh names PDF_UA_SAMPLES, and veraPDF on PATH"]
#[expect(
    clippy::too_many_lines,
    clippy::print_stdout,
    reason = "one walk read top to bottom, which prints its census"
)]
fn every_operation_over_the_pdf_ua_corpus_keeps_the_claim_or_names_the_loss() {
    require_the_sandbox();
    let Some(root) = samples() else {
        println!("pdf-ua-corpus: {SAMPLES_VARIABLE} names no directory here; nothing to walk");
        return;
    };
    let mut inputs = Vec::new();
    pdf_files(&root, &mut inputs);
    inputs.sort();
    let (Some(vera_one), Some(vera_two)) = (verapdf("ua1", &inputs), verapdf("ua2", &inputs))
    else {
        println!("pdf-ua-corpus: veraPDF is not on PATH here; nothing to walk");
        return;
    };
    let mut walked: Vec<(PathBuf, u32, Vec<u8>)> = Vec::new();
    let mut disagreements = Vec::new();
    let mut claiming = [0_usize; 2];
    for path in &inputs {
        let Ok(bytes) = std::fs::read(path) else {
            continue;
        };
        let named = path
            .strip_prefix(&root)
            .unwrap_or(path)
            .display()
            .to_string();
        let ours = Document::open(bytes.clone()).ok().and_then(|document| {
            let claim = Claim::of(&document)?;
            Some((claim.part_number(), pdfua::check(&document, &claim)))
        });
        let theirs = |part: u32| {
            if part == 2 { &vera_two } else { &vera_one }
                .get(path)
                .map(Vec::as_slice)
        };
        match ours {
            Some((Some(part @ (1 | 2)), unmet)) => {
                claiming[usize::from(part == 2)] += 1;
                match (unmet.is_empty(), theirs(part)) {
                    (true, Some([])) => walked.push((path.clone(), part, bytes)),
                    (true, failed) => disagreements.push(format!(
                        "input {named}: ours reads part {part} met, veraPDF fails {failed:?}"
                    )),
                    (false, Some([])) => disagreements.push(format!(
                        "input {named}: veraPDF reads part {part} met, ours finds {unmet:?}"
                    )),
                    (false, _) => {}
                }
            }
            _ => {
                for part in [1, 2] {
                    if theirs(part) == Some(&[]) {
                        disagreements.push(format!(
                            "input {named}: veraPDF reads part {part} met, ours reads no claim"
                        ));
                    }
                }
            }
        }
    }
    let written = Path::new(env!("CARGO_TARGET_TMPDIR")).join("pdf-ua-corpus");
    if written.exists() {
        std::fs::remove_dir_all(&written).expect("the last walk's outputs are removed");
    }
    std::fs::create_dir_all(&written).expect("the outputs' directory is made");
    let operations = operations();
    // Each input on a thread of its own rather than as an item of the pool's `par_iter`: an
    // operation's nested work (a decode, the archive's renders) would otherwise run the next input
    // on top of a waiting pool thread (ADR 3941, ADR 4251).
    let seen = pdf_model::own_threads::map(
        &walked,
        rayon::current_num_threads(),
        || (),
        |(), index, (path, part, bytes)| {
            let named = path
                .strip_prefix(&root)
                .unwrap_or(path)
                .display()
                .to_string();
            let mut seen = Vec::new();
            let mut kept = 0_usize;
            let mut keep = |output: &[u8]| {
                let file = written.join(format!("{index:05}-{kept:03}.pdf"));
                kept += 1;
                std::fs::write(&file, output).expect("a kept output is written");
                file
            };
            for (operation, plan, second) in &operations {
                match run(bytes, plan, *second) {
                    Err(refusal) => {
                        seen.push((
                            *operation,
                            Seen::Refused(refusal.to_string(), named.clone()),
                        ));
                    }
                    Ok((report, outputs)) if outputs.is_empty() => {
                        seen.push((
                            *operation,
                            if report.refused.is_empty() {
                                Seen::Third(format!(
                                    "{operation} of {named}: wrote nothing and refused nothing"
                                ))
                            } else {
                                Seen::Refused(
                                    report
                                        .refused
                                        .iter()
                                        .map(|declined| {
                                            format!("{}: {}", declined.subject, declined.detail)
                                        })
                                        .collect::<Vec<_>>()
                                        .join("; "),
                                    named.clone(),
                                )
                            },
                        ));
                    }
                    Ok((report, outputs)) => {
                        for (name, output) in outputs {
                            let outcome = match judge(operation, &report, &name, &output) {
                                Ok(_)
                                    if report.accessibility.iter().any(|settled| {
                                        settled.output == name
                                            && matches!(settled.settlement, Settlement::Kept(_))
                                    }) =>
                                {
                                    Seen::Kept(*part, format!("{named} -> {name}"), keep(&output))
                                }
                                Ok(_) => Seen::Named,
                                Err(failure) => Seen::Third(format!("{failure} ({named})")),
                            };
                            seen.push((*operation, outcome));
                        }
                    }
                }
            }
            // ADR 4219's whole copy writes no report, so it has no loss to name: a copy that does
            // not keep the claim and meet the part is the third outcome.
            let outcome = match fresh_copy(bytes) {
                Err(refusal) => Seen::Refused(refusal, named.clone()),
                Ok(copy) => {
                    let unmet = Document::open(copy.clone())
                        .ok()
                        .map(|read| Claim::of(&read).map(|claim| pdfua::check(&read, &claim)));
                    match unmet {
                        Some(Some(unmet)) if unmet.is_empty() => {
                            Seen::Kept(*part, format!("{named} -> fresh copy"), keep(&copy))
                        }
                        other => Seen::Third(format!("fresh copy of {named}: {other:?}")),
                    }
                }
            };
            seen.push(("fresh copy", outcome));
            seen
        },
    )
    .expect("the walk's threads start");
    let seen: Vec<(&'static str, Seen)> = seen.into_iter().flatten().collect();
    // Each kept output goes to veraPDF, the second reader (a) asks for.
    let mut census: BTreeMap<&'static str, Outcomes> = BTreeMap::new();
    let mut awaiting: Vec<(PathBuf, &'static str, u32, String)> = Vec::new();
    for (operation, seen) in seen {
        let tally = census.entry(operation).or_default();
        match seen {
            Seen::Refused(why, input) => tally.refused.entry(why).or_default().push(input),
            Seen::Named => tally.named += 1,
            Seen::Third(what) => tally.third.push(what),
            Seen::Kept(part, described, file) => awaiting.push((file, operation, part, described)),
        }
    }
    for part in [1, 2] {
        let files: Vec<PathBuf> = awaiting
            .iter()
            .filter(|(.., of, _)| *of == part)
            .map(|(file, ..)| file.clone())
            .collect();
        let read = verapdf(flavour(part), &files).expect("veraPDF answered for the inputs");
        for (file, operation, _, described) in awaiting.iter().filter(|(.., of, _)| *of == part) {
            let tally = census.entry(operation).or_default();
            match read.get(file).map(Vec::as_slice) {
                Some([]) => tally.kept += 1,
                Some(failed) => tally.third.push(format!(
                    "{operation}: {described} keeps part {part}, ours reads it met, veraPDF \
                     fails {failed:?} ({})",
                    file.display()
                )),
                None => tally.third.push(format!(
                    "{operation}: {described}: veraPDF did not answer ({})",
                    file.display()
                )),
            }
        }
    }
    println!(
        "pdf-ua-corpus: inputs {}, claiming part 1 {}, part 2 {}, read as meeting it by both {}",
        inputs.len(),
        claiming[0],
        claiming[1],
        walked.len()
    );
    // An input veraPDF fails and our check passes is the check's coverage, which is narrower than
    // the part by design; one our check fails and veraPDF passes is a reading to take to the clause.
    let coverage = disagreements
        .iter()
        .filter(|line| line.contains("ours reads part"))
        .count();
    println!(
        "pdf-ua-corpus: inputs the readers disagree on: {}, of which veraPDF alone fails {coverage}",
        disagreements.len()
    );
    for disagreement in &disagreements {
        println!("  {disagreement}");
    }
    let mut failures = Vec::new();
    for (operation, tally) in &census {
        println!(
            "pdf-ua-corpus: {operation}: (a) {} (b) {} refused {} (c) {}",
            tally.kept,
            tally.named,
            tally.refused.values().map(Vec::len).sum::<usize>(),
            tally.third.len()
        );
        // Each reason with its count and one input it was given for, so that a refusal that is
        // ours rather than the input's can be told from the input's own.
        for (reason, given) in &tally.refused {
            println!(
                "  refused {} times, first {}: {reason}",
                given.len(),
                given[0]
            );
        }
        failures.extend(tally.third.iter().cloned());
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
