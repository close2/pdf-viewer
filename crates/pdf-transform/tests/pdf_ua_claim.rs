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
    clippy::print_stderr,
    reason = "test code: a fixture that cannot exercise the rule must fail loudly, and the gate \
              prints each operation's verdict"
)]

use std::fmt::Write as _;

use pdf_archive::{Flavour, Level, Target};
use pdf_model::pdfua::{self, Claim, Settlement, Unshown};
use pdf_model::xmp::{PDFUAID, Xmp};
use pdf_syntax::Document;
use pdf_syntax::serialize::{ObjectStreams, Streams};
use pdf_transform::archive::{ArchivePlan, Authorisations, FormAnswers};
use pdf_transform::attachments::{Action, AttachmentsPlan, OnPage, Payload};
use pdf_transform::merge::{Input, MergePlan};
use pdf_transform::optimize::OptimizePlan;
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
            Marks::Text => {
                format!("/P <</MCID 0>> BDC BT /F1 12 Tf 20 100 Td ({word}) Tj ET EMC")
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
fn operations() -> Vec<(&'static str, Plan, bool)> {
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
            "attachments --attach --to-page",
            attach(Some(OnPage {
                page: 1,
                rect: None,
                icon: None,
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
        ("archive 2b", archive(Target::Two(Level::B)), false),
        ("archive 2u", archive(Target::Two(Level::U)), false),
        ("archive 2a", archive(Target::Two(Level::A)), false),
        ("archive 4", archive(Target::Four(Flavour::Plain)), false),
    ]
}

/// An archival conversion to `target`, authorising nothing.
fn archive(target: Target) -> Plan {
    Plan::Archive(ArchivePlan {
        source: 0,
        names: "out.pdf".parse().expect("a pattern"),
        target,
        authorised: Authorisations::default(),
        profile: None,
        press: None,
        substitute_fonts: true,
        supplied_fonts: std::collections::BTreeMap::new(),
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
        external_data: std::collections::BTreeMap::new(),
        clock: pdf_transform::archive::Clock::System,
    })
}

/// Each output a plan wrote, by name.
type Outputs = Vec<(String, Vec<u8>)>;

/// What one operation did to one input's claim: `Ok` for each output, or the refusal.
fn run(bytes: &[u8], plan: &Plan, second: bool) -> Result<(Report, Outputs), Refusal> {
    let sinks = MemorySinks::new();
    let mut sources = vec![Source::new(bytes.to_vec())];
    if second {
        sources.push(Source::new(bytes.to_vec()));
    }
    let report = apply(
        plan,
        &sources,
        &sinks,
        &Policy::default(),
        &Budget::default(),
    )?;
    Ok((report, sinks.into_outputs()))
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
        let mut runs: Vec<(String, Plan, bool, Vec<u8>)> = Vec::new();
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
            runs.push((operation.to_owned(), plan, second, claiming(part, annots)));
        }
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

/// 2505-P06: pages inserted by the update carry marked content the holder's tree does not hold,
/// so the holder's claim goes and the report names it.
#[test]
fn inserted_pages_take_the_claim_with_them() {
    let plan = operations()
        .into_iter()
        .find(|(operation, ..)| *operation == "update InsertPages")
        .expect("the operation is listed")
        .1;
    let bytes = claiming(Part::One, "");
    let (report, outputs) = run(&bytes, &plan, true).expect("it inserts");
    let output = Document::open(outputs[0].1.clone()).expect("it opens");
    assert_eq!(Claim::of(&output), None);
    let loss = report.accessibility[0]
        .settlement
        .loss()
        .expect("the loss is named");
    assert!(loss.contains("PDF/UA-1 identification removed"), "{loss}");
    assert!(
        outputs[0].1.starts_with(&bytes),
        "§7.5.6: the producer's bytes are untouched underneath"
    );
}

/// Runs `plan` over two different documents, `first` as source 0 and `second` as source 1.
fn run_two(first: &[u8], second: &[u8], plan: &Plan) -> (Report, Outputs) {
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
fn operation(name: &str) -> Plan {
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
/// language shall be declared"; ISO 32000-2 §14.9.2.2). Part 2's root keeps one `Document` (ISO
/// 14289-2 section 8.2.5.2), so there the second source's `Document` is a child of it.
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
        if matches!(part, Part::Two) {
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
        }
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
    let (report, outputs) = run(&claiming(Part::One, ""), &plan, false).expect("it inserts");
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
        let page = pdf_model::Pages::new(&output).every().swap_remove(0);
        let annots = output.get_key(&page.expect("page 1").dict, "Annots");
        let annot = output.resolve(&annots.as_array().expect("an array")[0]);
        let annot = annot.as_dict().expect("an annotation");
        assert!(annot.get("StructParent").is_some());
        assert!(annot.get("Contents").is_some());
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
                let path = std::path::Path::new(&directory).join(format!("line-{name}.pdf"));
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

/// Each page of `bytes`, its content stream decoded.
fn page_contents(bytes: &[u8]) -> Vec<String> {
    let document = Document::open(bytes.to_vec()).expect("the output opens");
    let pages = pdf_model::Pages::new(&document);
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
