//! The veraPDF corpus, read as a population of witnesses rather than as an answer key.
//!
//! # What the corpus is, and the one thing it is not
//!
//! `doc/veraPDF-corpus` is a few thousand **atomic** documents, each built to exercise one
//! clause: the directory names the clause (`PDF_A-4/6.9 Embedded files`) and the file name
//! carries the test number and the verdict its author intended
//! (`…6-9-t02-fail-a.pdf`, `…6-9-t03-pass-a.pdf`). It is CC BY 4.0, which is what makes it
//! usable here at all; `doc/third-party-data.md` records the reading.
//!
//! **The intended verdict is somebody's reading of ISO 19005, and `CLAUDE.md` principle 5 is
//! explicit about what that is worth.** Agreement raises confidence that this crate read the
//! clause correctly. Disagreement is a question to take back to `doc/pdfa/`, and it has three
//! possible answers — this crate is wrong, the corpus is wrong, or the clause is genuinely
//! ambiguous — which have three different consequences. So this file **reports** and does not
//! gate: it prints where the two readings differ, by clause, and a round adjudicates each one
//! against the standard. Turning an adjudicated expectation into a gate is a later step and a
//! deliberate one.
//!
//! Ignored by default, because the corpus is 239 MB that no checkout is required to have:
//!
//! ```sh
//! cargo test -p pdf-archive --test corpus -- --ignored --nocapture
//! ```

// no sandbox worker: the validator reads the object graph and §7.4's standard filters and interprets no page, so no image reaches `pdf-sandbox` and no column here moves with the worker's presence (`tools/conformance/tests/sandbox_gates.rs`).

#![expect(
    clippy::print_stdout,
    reason = "test code whose entire product is a report a person reads"
)]

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use pdf_archive::{Flavour, Level, Outcome, Target, check};
use pdf_syntax::{Document, FileBytes};

/// A disagreement that has been read against the standard, and how it was ruled.
///
/// # The owner's rule, stated on 2026-09-07
///
/// "If something is ambiguous, we trust veraPDF. Not when it's in conflict — then the spec
/// wins, unless I say otherwise." The words are the owner's, and they are deliberately not a
/// rustdoc blockquote: `tools/conformance` reads one as a claim to be quoting ISO 32000-2, and
/// this is a statement about who decides rather than about what a clause says.
///
/// Two buckets, and **the order of the test is the whole discipline**: the clause is read
/// *first*, and only a clause that genuinely fails to decide reaches the second bucket. A
/// disagreement is never evidence of ambiguity by itself — that inference is the one
/// `CLAUDE.md` principle 5 forbids, because it turns every difference into a licence to copy.
///
/// The three rulings are the set whether or not the table uses each, because the *set* is the
/// policy: a reader of this table has to be able to see that "the standard decided against us"
/// and "the standard did not decide" are available answers, or the only ruling ever recorded will
/// be the comfortable one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Ruling {
    /// The clause decides, and it decides for this crate. The corpus is wrong.
    ///
    /// Recorded rather than silently tolerated: a disagreement nobody has read looks exactly
    /// like one somebody has, and the point of this table is to tell them apart.
    SpecAgainstTheCorpus,
    /// The clause decides, and it decides against this crate. Work owed, not a ruling.
    SpecAgainstUs,
    /// The clause genuinely does not decide, so veraPDF's reading is adopted as a **choice**.
    ///
    /// Never written without the sentence saying *what* is undecided. `CLAUDE.md` requires a
    /// silence in the standard to be argued rather than asserted, and warns that such a claim
    /// decays — so each of these is revisitable, and the reason is what a later round revisits.
    /// Until the row follows the choice the file disagrees, and the change is owed as
    /// [`Ruling::SpecAgainstUs`]'s is.
    AmbiguousSoTheirs,
}

/// Every disagreement that has been adjudicated, so that a sweep can show only the new ones.
///
/// Keyed by the folder a witness sits in and by the corpus file's own name, which names the
/// clause it is about. The name alone is not a key: the parts' folders reuse a test number for
/// different tests — `PDF_A-2b`'s `6-2-5-t05-fail-a` states a rendering intent, `PDF_A-4`'s a
/// halftone — and a ruling read against one would settle the other unread.
///
/// Each ruling is read against the clause and the edition of ISO 32000 that the witness's part
/// binds — ISO 32000-1:2008 for part 2, ISO 32000-2 for part 4 — each as its agreed errata correct
/// it (ADR 3581), and states the sentence that decides it: ISO 19005 and ISO 32000-1 by section
/// and in paraphrase, ISO 32000-2 verbatim in quotation marks. ADR 6389 is the reading of each.
static ADJUDICATED: &[(&str, &str, Ruling, &str)] = &[
    (
        "PDF_A-2b",
        "veraPDF test suite 6-2-5-t03-fail-b.pdf",
        Ruling::SpecAgainstTheCorpus,
        "a Type 5 halftone whose Red, Green and Blue components state no TransferFunction, \
         expected to fail ISO 19005-2 section 6.2.5, which permits the entry only as ISO 32000-1 \
         requires it. ISO 32000-1 requires it of a component of a type 5 halftone that represents \
         a nonprimary or nonstandard primary colour component (the TransferFunction entries of \
         its Tables 130 to 133), and its 10.5.5.6 names Gray, the three components of DeviceRGB \
         and the four of DeviceCMYK as the primary colour components for the standard native \
         device colour spaces. So the entry is not required of these three, and the file \
         conforms. ISO 32000-2 §10.6.5.6 lists the same components as the \"Primary colour \
         components for the standard native device colour spaces\", and its errata #310 and \
         #311 leave the list as it was. The witness's outline calls the three non-primary.",
    ),
    // ISO 19005-2 section 6.6.2.3.3. TechNote 0010's A029, which the ISO working group resolved
    // parts 1 to 3 are read with, lets an extension schema that defines no custom value types
    // omit `pdfaSchema:valueType`, and a value type that defines no structured fields omit
    // `pdfaType:field`, a validator treating each absence as an empty array
    // (`crate::clarification`). It names those two fields and no other, so `-t01-pass-e`, which
    // omits the first, agrees, and the witness below, which omits `pdfaSchema:property`, does
    // not. `-t03-fail-b` omits `pdfaType:field` and is named a fail; A029 permits that absence,
    // and the file is a `missed` for another clause's fault this crate does not yet check — its
    // `fs:property1` carries a `cvt:field1` that no value type describes, section 6.6.2.3.1's
    // question about a custom structure's fields.
    //
    // This ruling is the first to revisit if the owner exercises the fourth path `crate::errata`
    // and ADR 0922 reserve to them: following veraPDF where the standard decides otherwise.
    (
        "PDF_A-2b",
        "veraPDF test suite 6-6-2-3-3-t05-pass-a.pdf",
        Ruling::SpecAgainstTheCorpus,
        "an extension schema with no pdfaSchema:property, named a pass. ISO 19005-2 section \
         6.6.2.3.2's last sentence requires every field section 6.6.2.3.3's tables describe to be \
         present in any extension schema container schema, and its Table 3 lists \
         pdfaSchema:property. TechNote 0010's A029 relieves pdfaSchema:valueType and \
         pdfaType:field and no other field. The witness's outline credits the pass to the PDF \
         Validation TWG's view that the field is not essential for validating custom \
         properties; no ISO resolution and no erratum agreed in pdf-issues states that view \
         (issue #578, the one open question on these tables, asks about value types), so under \
         ADR 3581 it is not the standard and the published sentence governs. veraPDF's \
         implementation reads the sentence as this crate does: veraPDF-library issue #1257 is a \
         file failed for this missing field, closed with the maintainer confirming the file was \
         at fault.",
    ),
    // ISO 19005-4 section 6.2.5, as erratum #314 corrects it, states no transfer-function
    // provision, and three PDF/A-4 witnesses exercise the sentence the correction removed.
    // `crate::errata` carries the erratum.
    (
        "PDF_A-4",
        "veraPDF test suite 6-2-5-t05-fail-a.pdf",
        Ruling::SpecAgainstTheCorpus,
        "a Type 5 halftone whose Red, Green and Blue components state no TransferFunction, \
         expected to fail ISO 19005-4 section 6.2.5. PDF Association issue #314, ISO approved, \
         removes that subclause's TransferFunction sentence from part 4 altogether, so no part 4 \
         target is held to it, and under ADR 3581 the corrected text is the standard. The \
         witness follows part 4's NOTE 1, which treats every colourant but the four of \
         DeviceCMYK as needing the entry; held to the published sentence it would conform \
         anyway, since ISO 32000-2 §10.6.5.6 lists Red, Green and Blue among the \"Primary \
         colour components for the standard native device colour spaces\", and §10.5 names the \
         same eight, a transfer function \"for red, green, blue, and gray or their complements \
         cyan, magenta, yellow, and black\". PDF_A-2b's 6-2-5-t03-fail-b is the same \
         construction under part 2, where the provision stands.",
    ),
    (
        "PDF_A-4",
        "veraPDF test suite 6-2-5-t05-fail-b.pdf",
        Ruling::SpecAgainstTheCorpus,
        "a Type 5 halftone whose Cyan, Magenta, Yellow and Black components state a \
         TransferFunction, expected to fail ISO 19005-4 section 6.2.5. This crate reads the \
         published sentence as the corpus does — held to ISO 19005-2 section 6.2.5 the file is \
         failed under graphics/halftone-transfer-function-only-where-required, at object 15's \
         Cyan — and passes it at part 4 for one reason: issue #314, ISO approved, removed the \
         sentence from part 4. The ruling records an erratum rather than a reading.",
    ),
    (
        "PDF_A-4",
        "veraPDF test suite 6-2-5-t05-fail-c.pdf",
        Ruling::SpecAgainstTheCorpus,
        "a Type 1 halftone set as a graphics state's HT with a TransferFunction, which the base \
         standard requires only of a type 5 halftone's component. The same erratum: held to ISO \
         19005-2 section 6.2.5 the file is failed at object 12's HT entry, and part 4 no longer \
         states the sentence that would fail it.",
    ),
    (
        "PDF_A-2u",
        "veraPDF test suite 6-2-11-7-2-t01-fail-f.pdf",
        Ruling::SpecAgainstTheCorpus,
        "a Type 0 font whose descendant CIDFont states the Adobe registry and the Japan1 \
         ordering and which has no ToUnicode, expected to fail ISO 19005-2 section 6.2.11.7.2. \
         The subclause's third exemption names Type 0 fonts whose descendant CIDFont uses the \
         Adobe-GB1, Adobe-CNS1, Adobe-Japan1 or Adobe-Korea1 character collection, so the font \
         is exempt; no erratum in pdf-issues and no item of TechNote 0010 narrows the \
         exemption. The witness's outline states the exempt condition as its reason for \
         failing, and its siblings -pass-h, -pass-i and -pass-j are the same construction over \
         Korea1, GB1 and CNS1, named passes. The file is failed here for another fault, under \
         section 6.2.11.3.1: its CIDFont's supplement is above its CMap's, which erratum #77 \
         forbids as ADR 3582 reads it and the printed clause permits.",
    ),
    // ISO 19005-4 section 6.7.5. veraPDF implements no rule for it, nor for part 2's section
    // 6.6.6, which is why every witness in both directories is named a pass. Part 2's
    // `6-6-6-t01-pass-b`, `-c` and `-d` agree: TechNote 0010's A021 reads parts 2 and 3's
    // history requirements as the writing application's, and
    // `metadata/provenance-recorded-action-fields` is a `Check::OutsideValidation` row on that
    // record. Part 4's two below do not, for the reason their rulings give.
    (
        "PDF_A-4",
        "veraPDF test suite 6-7-5-t01-pass-b.pdf",
        Ruling::SpecAgainstTheCorpus,
        "a recorded action whose time field is spelled When, named a pass. XML names are \
         case-sensitive, and the witness's outline says the when field is not specified, so \
         the two readings agree that it is absent and differ on whether that fails. ISO 19005-4 \
         section 6.7.5 requires the action and when fields of every action xmpMM:History \
         records, and only recommends parameters, softwareAgent and instanceID. TechNote 0010's \
         A021, which reads the history's requirements as the writing application's, names \
         parts 2 and 3 alone, and part 4 — the part its note says the proposal was accepted in \
         principle for — made parameters, the field A021's background objects to, a \
         recommendation and kept action and when required.",
    ),
    (
        "PDF_A-4",
        "veraPDF test suite 6-7-5-t01-pass-c.pdf",
        Ruling::SpecAgainstTheCorpus,
        "a recorded action stating parameters and when and no action field, named a pass. The \
         same sentence of ISO 19005-4 section 6.7.5 requires action and when of every recorded \
         action, so the field this one omits is one of the two part 4 requires.",
    ),
    (
        "PDF_A-2b",
        "veraPDF test suite 6-6-4-t01-pass-b.pdf",
        Ruling::AmbiguousSoTheirs,
        "an identification schema stating 2016 as its pdfaid:amd, named a pass. ISO 19005-2 \
         section 6.6.4 gives the identifier's form — the amendment number and the year \
         separated by a colon — for a file that conforms to a version of the part an amendment \
         defines, and its last paragraph says the identification values do not by themselves \
         determine conformance. **What is undecided** is whether stating pdfaid:amd puts a file \
         under that sentence. Read as the file naming the amendment it conforms to, 2016 is \
         malformed; read as a condition on the file's conformance, which a stated value does \
         not establish, the sentence does not reach a file that conforms to the part as \
         published, and Table 8 types the property an open choice of text. The corpus passes \
         the file, so veraPDF's reading is adopted. metadata/identification-amendment-form \
         judges a stated value and the converter cuts by the same judgement \
         (malformed_amendment_identifiers), so the row and the converter's answer change \
         together, in lane 4 (ADR 6389).",
    ),
    (
        "PDF_A-4e",
        "veraPDF test suite 6-2-4-3-t02-fail-a.pdf",
        Ruling::SpecAgainstUs,
        "a 3D stream whose ColorSpace is DeviceRGB, in a file with no output intent, expected to \
         fail ISO 19005-4 section 6.2.4.3. **The corpus is right.** Section 6.2.4.3 permits \
         DeviceRGB only where a device-independent DefaultRGB is set when it is used, the \
         blending space then current is a device-independent RGB-based one, or the PDF/A output \
         intent then current has an RGB destination profile. ISO 32000-2's Table 311 makes the \
         key \"The RGB colour space in which the 3D artwork's colour values are encoded\", and \
         erratum #18, ISO approved, adds: \"If the name is DeviceRGB and the page where the \
         annotation referencing the 3D stream is used has a DefaultRGB color space, then the \
         DefaultRGB color space shall be used (see 8.6.5.6 Default colour spaces).\" So the key \
         is a use of DeviceRGB, remapped by the page's default as section 6.2.4.3's first \
         condition names, and the subclause binds it; Annex B.2.3 says what a processor that \
         colour-manages 3D artwork does and exempts no file. The row that reaches a 3D stream's \
         ColorSpace is owed with the converter's answer to it, in lane 4 (ADR 6389).",
    ),
    // ISO 19005-2 section 6.6.2.3.1, read against the September 2005 XMP edition part 2 names
    // (`doc/adr/1991`, `doc/adr/2020`).
    (
        "PDF_A-2b",
        "veraPDF test suite 6-6-2-3-1-t07-pass-m.pdf",
        Ruling::SpecAgainstTheCorpus,
        "an xmp:Rating of 1.0, named a pass. ISO 19005-2 section 6.6.2.3.1 admits the \
         predefined schemas of the XMP Specification, which the part names only in its \
         bibliography, as the September 2005 edition. That edition types xmp:Rating a closed \
         choice of Integer and defines an Integer as a decimal numeric string with an optional \
         sign — its Real is the type that admits a decimal point — so 1.0 is not a value of the \
         property's type, and TechNote 0010's A020, which the working group resolved parts 1 to \
         3 are read with, judges a value by its type alone and an Integer as the XMP \
         Specification defines it. The witness's outline names its subject as the property's \
         place in the 2005 edition's basic schema, which this crate grants: the sibling \
         -t07-pass-l states 1 and passes. The corpus reads the later editions' Real.",
    ),
];

/// Whether a file's disagreement with this crate has already been read against the clause.
fn adjudicated(folder: &str, path: &Path) -> Option<(Ruling, &'static str)> {
    let name = path.file_name()?.to_str()?;
    ADJUDICATED
        .iter()
        .find(|(at, file, _, _)| *at == folder && *file == name)
        .map(|(_, _, ruling, why)| (*ruling, *why))
}

/// The rulings no disagreement reached in a sweep of the folders it visited.
///
/// A ruling records a reading of a clause against a witness that disagreed. When the witness
/// agrees — the row it named was built, or the corpus was corrected — or is no longer in the
/// corpus, the ruling's sentence describes nothing, and it is read again rather than left to
/// settle a file that no longer needs it.
fn unreached_rulings(
    swept: &[&str],
    reached: &BTreeSet<(String, String)>,
) -> Vec<(&'static str, &'static str)> {
    ADJUDICATED
        .iter()
        .filter(|(folder, _, _, _)| swept.contains(folder))
        .filter(|(folder, file, _, _)| {
            !reached.contains(&((*folder).to_owned(), (*file).to_owned()))
        })
        .map(|(folder, file, _, _)| (*folder, *file))
        .collect()
}

/// Where the corpus is, when somebody has fetched it.
fn corpus() -> Option<PathBuf> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../doc/veraPDF-corpus");
    root.is_dir().then_some(root)
}

/// What a corpus file's own name says about it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Intended {
    /// The author built it to conform.
    Pass,
    /// The author built it to break the clause its directory names.
    Fail,
}

/// The clause a file exercises and the verdict its author intended, from its path.
///
/// The corpus states both in its own naming pattern, which its README describes as deliberate:
/// the directory names the clause and the file name carries `-pass-` or `-fail-`. Reading them
/// rather than maintaining a table beside them means a corpus update cannot silently desynchronise
/// from this test.
fn intent(path: &Path) -> Option<(String, Intended)> {
    let name = path.file_name()?.to_str()?;
    let intended = if name.contains("-fail-") {
        Intended::Fail
    } else if name.contains("-pass-") {
        Intended::Pass
    } else {
        return None;
    };
    let directory = path.parent()?.file_name()?.to_str()?;
    // `6.9 Embedded files` — the clause is the leading number.
    let clause = directory.split_whitespace().next()?.to_owned();
    clause
        .starts_with(|c: char| c.is_ascii_digit())
        .then_some((clause, intended))
}

/// Every `.pdf` under one directory, sorted, so a run is reproducible.
fn documents(root: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut stack = vec![root.to_owned()];
    while let Some(directory) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&directory) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                stack.push(path);
            } else if path
                .extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("pdf"))
            {
                out.push(path);
            }
        }
    }
    out.sort();
    out
}

/// What this crate said about one corpus file, against what its name said.
#[derive(Debug, Default, Clone)]
struct Tally {
    /// Both readings agree.
    agreed: usize,
    /// The corpus expects a failure and this crate found none — a rule not yet implemented, or
    /// a reading of the clause that differs.
    missed: usize,
    /// The corpus expects conformance and this crate found a failure. **The serious column**: a
    /// false positive is a validator telling a user their conforming file does not conform.
    over: usize,
    /// The document could not be opened at all.
    unreadable: usize,
    /// The corpus expected a failure, this crate found one, but under a **different** clause.
    ///
    /// Not a disagreement, and counting it as one was a defect in this harness rather than in the
    /// crate: several of ISO 19005's clauses state their requirement by *delegating* to another —
    /// Section 6.2.2 says a content stream's rendering intent shall conform to section 6.2.6, and
    /// its resource rule carries the file-structure clauses' requirements about `Length` and about
    /// names — so a witness filed under the delegating clause is correctly failed under the
    /// delegated one. Adding a duplicate row under the referring clause would make a report state
    /// one fault twice.
    ///
    /// Kept as its own column rather than folded into `agreed`, because the two are different
    /// facts: this crate caught the document, and it caught it somewhere else.
    elsewhere: usize,
    /// Disagreements already read against the clause and ruled on.
    ///
    /// Subtracted from the two columns above rather than hidden: a sweep's value is that the
    /// *new* disagreements stand out, and one that re-reported every settled one would bury
    /// them.
    settled: usize,
    /// The names behind `settled`, so that a sweep can say which rulings it reached.
    settled_names: Vec<String>,
    /// The names behind `missed`, so the column can be worked on rather than only counted.
    ///
    /// A number tells a reader how much is left and nothing about what; twenty-three names fit
    /// on a screen and each one is a document some author wrote to break a specific rule.
    missed_names: Vec<String>,
    /// The names behind `over`, for the same reason and more urgently: each is a conforming
    /// document this crate tells a user does not conform, and the column is worked by reading
    /// the file, which needs its name.
    over_names: Vec<String>,
}

/// Whether a judgement's citation names this clause, and not one that merely starts with it.
///
/// `Clauses::citation` writes `ISO 19005-2 section 6.1.13`, so the match is on the text after
/// `section ` — and it has to end there. A bare `contains` would let section 6.1.1 match section
/// 6.1.13's
/// citation and score a witness against the wrong row; the corpus has both numbers, so this is
/// a real collision rather than a hypothetical one.
fn cites(citation: &str, clause: &str) -> bool {
    let needle = format!("section {clause}");
    citation.match_indices(&needle).any(|(at, _)| {
        let after = citation
            .get(at.saturating_add(needle.len())..)
            .unwrap_or_default();
        !after.starts_with(|c: char| c.is_ascii_digit() || c == '.')
    })
}

#[test]
fn a_citation_names_one_clause_and_not_the_one_it_starts_with() {
    let citation = "ISO 19005-2 section 6.1.13";
    assert!(cites(citation, "6.1.13"));
    // The collision this guards is in the corpus: both section 6.1.1 and section 6.1.13 have
    // witnesses, and a
    // `contains` would score every section 6.1.13 failure against section 6.1.1's row as well.
    assert!(!cites(citation, "6.1.1"));
    assert!(!cites(citation, "6.1"));
    assert!(cites("ISO 19005-4 section 6.9", "6.9"));
    assert!(!cites("ISO 19005-4 section 6.9", "6.10"));
}

/// Runs one target's corner of the corpus and tallies the two readings by clause.
fn sweep(root: &Path, folder: &str, target: Target) -> BTreeMap<String, Tally> {
    let mut by_clause: BTreeMap<String, Tally> = BTreeMap::new();
    for path in documents(&root.join(folder)) {
        let Some((clause, intended)) = intent(&path) else {
            continue;
        };
        let tally = by_clause.entry(clause.clone()).or_default();
        let Ok(bytes) = FileBytes::on_disk(&path) else {
            tally.unreadable = tally.unreadable.saturating_add(1);
            continue;
        };
        let Ok(document) = Document::open(bytes) else {
            tally.unreadable = tally.unreadable.saturating_add(1);
            continue;
        };
        let report = check(&document, target);
        // Only the clause this file is *about*: a corpus document built to break section 6.9 may
        // well break something else incidentally, and counting that against it would measure the
        // fixture rather than this crate.
        let failures = || {
            report
                .judgements
                .iter()
                .filter(|judgement| matches!(judgement.outcome, Outcome::Failed { .. }))
        };
        let touched = failures().any(|judgement| cites(&judgement.citation, &clause));
        let anywhere = failures().next().is_some();
        match (intended, touched) {
            (Intended::Fail, true) | (Intended::Pass, false) => {
                tally.agreed = tally.agreed.saturating_add(1);
            }
            _ if adjudicated(folder, &path).is_some() => {
                tally.settled = tally.settled.saturating_add(1);
                if let Some(name) = path.file_name().and_then(|name| name.to_str()) {
                    tally.settled_names.push(name.to_owned());
                }
            }
            // The corpus wanted this document failed and it is failed, under a clause that
            // states the requirement rather than the one whose directory it sits in.
            (Intended::Fail, false) if anywhere => {
                tally.elsewhere = tally.elsewhere.saturating_add(1);
            }
            (Intended::Fail, false) => {
                tally.missed = tally.missed.saturating_add(1);
                if let Some(name) = path.file_name().and_then(|name| name.to_str()) {
                    tally.missed_names.push(name.to_owned());
                }
            }
            (Intended::Pass, true) => {
                tally.over = tally.over.saturating_add(1);
                if let Some(name) = path.file_name().and_then(|name| name.to_str()) {
                    tally.over_names.push(name.to_owned());
                }
            }
        }
    }
    by_clause
}

/// Prints one sweep, clause by clause.
fn report(name: &str, by_clause: &BTreeMap<String, Tally>) {
    let mut total = Tally::default();
    let mut missed: Vec<String> = Vec::new();
    let mut over: Vec<String> = Vec::new();
    println!("\n== {name} ==");
    println!("  clause  agreed  missed  over  settled  elsewhere  unreadable");
    for (clause, tally) in by_clause {
        println!(
            "  {clause:<7} {:>6} {:>7} {:>5} {:>8} {:>10} {:>11}",
            tally.agreed,
            tally.missed,
            tally.over,
            tally.settled,
            tally.elsewhere,
            tally.unreadable
        );
        total.agreed = total.agreed.saturating_add(tally.agreed);
        total.missed = total.missed.saturating_add(tally.missed);
        total.over = total.over.saturating_add(tally.over);
        total.settled = total.settled.saturating_add(tally.settled);
        for name in &tally.missed_names {
            missed.push(format!("{clause}  {name}"));
        }
        for name in &tally.over_names {
            over.push(format!("{clause}  {name}"));
        }
        total.elsewhere = total.elsewhere.saturating_add(tally.elsewhere);
        total.unreadable = total.unreadable.saturating_add(tally.unreadable);
    }
    println!(
        "  {:<7} {:>6} {:>7} {:>5} {:>8} {:>10} {:>11}",
        "all",
        total.agreed,
        total.missed,
        total.over,
        total.settled,
        total.elsewhere,
        total.unreadable
    );
    println!(
        "  `missed`    a requirement not implemented, or a clause read differently\n  \
         `over`      this crate failing a document its author built to conform — the column\n              \
         that matters, and every one is a question for doc/pdfa/ before it is a bug\n  \
         `settled`   a disagreement already read against the clause and ruled on\n  \
         `elsewhere` caught, under the clause that states the rule rather than the one whose\n              \
         directory the witness sits in — a delegation, not a disagreement"
    );
    if !over.is_empty() {
        println!("  the `over` documents, by the clause their name claims:");
        for line in &over {
            println!("    {line}");
        }
    }
    if !missed.is_empty() {
        println!("  the `missed` documents, by the clause their name claims:");
        for line in &missed {
            println!("    {line}");
        }
    }
}

/// The corpus's folders this test sweeps, each with the target its witnesses are written for.
fn sweeps() -> [(&'static str, Target); 6] {
    [
        ("PDF_A-4", Target::Four(Flavour::Plain)),
        ("PDF_A-4f", Target::Four(Flavour::F)),
        ("PDF_A-4e", Target::Four(Flavour::E)),
        ("PDF_A-2b", Target::Two(Level::B)),
        ("PDF_A-2u", Target::Two(Level::U)),
        ("PDF_A-2a", Target::Two(Level::A)),
    ]
}

#[test]
fn every_ruling_names_a_swept_folder_and_one_witness() {
    let folders = sweeps().map(|(folder, _)| folder);
    let mut keys = BTreeSet::new();
    for (folder, file, _, _) in ADJUDICATED {
        assert!(
            folders.contains(folder),
            "{folder} is no folder this test sweeps, so its ruling could never settle {file}"
        );
        assert!(
            keys.insert((folder, file)),
            "{folder}/{file} is ruled twice"
        );
    }
}

#[test]
fn a_ruling_no_disagreement_reached_is_named() {
    let folders = sweeps().map(|(folder, _)| folder);
    let every: BTreeSet<(String, String)> = ADJUDICATED
        .iter()
        .map(|(folder, file, _, _)| ((*folder).to_owned(), (*file).to_owned()))
        .collect();
    let none: [(&str, &str); 0] = [];
    assert_eq!(unreached_rulings(&folders, &every), none);
    assert_eq!(
        unreached_rulings(&folders, &BTreeSet::new()).len(),
        ADJUDICATED.len()
    );
    // A folder the sweep did not visit says nothing about the rulings filed under it.
    assert_eq!(unreached_rulings(&[], &BTreeSet::new()), none);
}

#[test]
#[ignore = "needs doc/veraPDF-corpus, which is 239 MB and not part of a checkout"]
fn the_two_readings_of_iso_19005_compared_clause_by_clause() {
    let Some(root) = corpus() else {
        println!("doc/veraPDF-corpus is not here; nothing to compare");
        return;
    };
    let mut swept = Vec::new();
    let mut reached = BTreeSet::new();
    for (folder, target) in sweeps() {
        if !root.join(folder).is_dir() {
            continue;
        }
        let by_clause = sweep(&root, folder, target);
        for tally in by_clause.values() {
            for name in &tally.settled_names {
                reached.insert((folder.to_owned(), name.clone()));
            }
        }
        swept.push(folder);
        report(folder, &by_clause);
    }
    let unreached = unreached_rulings(&swept, &reached);
    println!(
        "\n== rulings no disagreement reached: {} ==",
        unreached.len()
    );
    for (folder, file) in unreached {
        println!("  {folder}/{file}: the witness agrees or is gone, so its ruling is read again");
    }
}
