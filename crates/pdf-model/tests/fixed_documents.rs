//! Re-runs the check every round that fixed a document outside the gates wrote down.
//!
//! **Why this exists is a merge, not a document.** The corpus, oracle and raster gates walk
//! `doc/pdf.js`; a fix found by ranking the `SafeDocs` crawl is measured once, by the round that
//! makes it, in a tree that does not yet contain its neighbours' work. Two branches that touch
//! no common line can then defeat each other with every gate green (ADR 0458). `doc/todo/03`
//! states the rule
//! this discharges: **a round that fixes a document no gate covers records the check, not just
//! the result, and the merge round re-runs those checks.**
//!
//! The rows live in `doc/checks/fixed-documents.toml`, which is the appendable half; this file
//! is the one command that runs them. Each row states two things a round can observe about a
//! page without a second renderer in the room:
//!
//! - **what it reports** — [`pdf_model::Interpretation::unsupported`], which is what caught the
//!   regression that led here;
//! - **how much ink it lays down** — because a third of the seeded documents were *silent* both
//!   before and after their fix, drawn black or blank or inverted with nothing to say so, and a
//!   report-only check could not see one of them come back.
//!
//! **Not a gate over the crawl and deliberately not one.** It holds documents whose defect
//! somebody has already read against a clause; it is a regression check, so a row appears here
//! only once its fix is understood.
//!
//! It **skips, loudly, where the documents are absent** — `corpus-cache` is a machine-local
//! crawl and not in the repository — because a smaller population is the one reason a check
//! like this can be silent without being wrong.

#![expect(
    clippy::print_stdout,
    reason = "a gate whose output is what a person reads to see what moved"
)]

use std::path::{Path, PathBuf};

use pdf_render::{Rasterizer as _, TargetSpec};
use pdf_syntax::Document;
use render_cpu::CpuRasterizer;

/// What a row says about a page's ink.
///
/// A named pair rather than an `Option`, because "this row deliberately pins nothing" is a
/// statement a round makes and not the absence of one.
#[derive(Debug, Clone, PartialEq)]
enum Ink {
    /// The fix this row stands for was about a report rather than about pixels.
    Unpinned,
    /// The page's ink must lie inside this band.
    Band {
        /// Lowest ink the page may lay down.
        low: f64,
        /// Highest.
        high: f64,
    },
    /// The page must not rasterise at all: a backend bound refuses it, in these words.
    ///
    /// The third thing a round can fix about a page, after a report and a picture — a page
    /// that never *finished*. Pinning it as a band would be meaningless (there is no raster)
    /// and pinning it as [`Ink::Unpinned`] would let the refusal go away silently, which is
    /// the one direction that matters: a bound that stops firing turns this row from a third
    /// of a second into ten minutes.
    ///
    /// The words are carried here rather than in [`Row::reports`], which is about what the
    /// *interpretation* said, and they are mandatory: a refusal row that pinned only "it did
    /// not draw" would pass for a target that failed to size, which is trap 27 exactly.
    Refused {
        /// A substring the refusal's own sentence must contain.
        naming: String,
    },
}

/// One row of `doc/checks/fixed-documents.toml`.
#[derive(Debug)]
struct Row {
    /// Where the document is, relative to the repository root.
    path: String,
    /// Which page, one-based.
    page: usize,
    /// The session that fixed it, for the history file a reader will want next.
    session: u32,
    /// Substrings that must each appear in some report, and no other report may appear.
    ///
    /// Empty means the page must report nothing at all, which is a stronger statement than
    /// "nothing unexpected" and is the one most of these rows want.
    reports: Vec<String>,
    /// What the row pins about the page's ink.
    ink: Ink,
    /// What the defect was, in one line.
    why: String,
}

/// The scalar this check calls a page's ink: the mean of `255 − luma` over the raster.
///
/// **Ours, over our own raster, and not the ranking's number.** `doc/todo/00` step 7 measures
/// ink through `ImageMagick` over panels from four renderers in order to *compare* renderers;
/// nothing is being compared here, so what is wanted is a number this tree can reproduce
/// exactly from its own pixels, and this is that. The two are the same quantity and will not
/// be the same figure, which is why they have the formula written beside them.
///
/// Rec. 709 luma, and alpha ignored for the reason `doc/todo/00` gives about `-alpha off`:
/// folding an opacity channel into a grey mean halves it.
fn ink(pixels: &[u8]) -> f64 {
    let mut total = 0.0_f64;
    let mut count = 0_u64;
    for pixel in pixels.as_chunks::<4>().0 {
        let [red, green, blue] = [pixel[0], pixel[1], pixel[2]].map(f64::from);
        total += 255.0 - 0.2126_f64.mul_add(red, 0.7152_f64.mul_add(green, 0.0722 * blue));
        count = count.saturating_add(1);
    }
    if count == 0 {
        return 0.0;
    }
    #[expect(
        clippy::cast_precision_loss,
        reason = "a pixel count of a page; f64 is exact to 2^53"
    )]
    let pixels = count as f64;
    total / pixels
}

/// The repository root, from this crate's manifest directory.
fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Reads an `ink` value: `low .. high`, `refused` for [`Ink::Refused`], or empty for
/// [`Ink::Unpinned`].
fn band(value: &str, at: usize) -> Result<Ink, String> {
    if value.is_empty() {
        return Ok(Ink::Unpinned);
    }
    if let Some(naming) = value.trim().strip_prefix("refused:") {
        let naming = naming.trim();
        if naming.is_empty() {
            return Err(format!("line {at}'s `refused:` names no words to expect"));
        }
        return Ok(Ink::Refused {
            naming: naming.to_owned(),
        });
    }
    let (low, high) = value
        .split_once("..")
        .ok_or_else(|| format!("line {at}'s ink is not `low .. high`"))?;
    let number = |part: &str| {
        part.trim()
            .parse::<f64>()
            .map_err(|_| format!("line {at}'s ink bound is not a number"))
    };
    Ok(Ink::Band {
        low: number(low)?,
        high: number(high)?,
    })
}

/// Reads the rows, or says what is wrong with the file.
///
/// A hand-written parser for a hand-written file, following `tools/conformance`'s precedent of
/// reading a small subset rather than buying a parser. **Anything it does not recognise is an
/// error rather than a skipped line**, which is the whole difference between a check a round
/// can append to and a check a round can silently append nothing to.
fn rows(text: &str) -> Result<Vec<Row>, String> {
    let mut found = Vec::new();
    let mut partial: Option<Partial> = None;
    for (index, line) in text.lines().enumerate() {
        let at = index.saturating_add(1);
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if line == "[[document]]" {
            if let Some(previous) = partial.take() {
                finish(previous, at, &mut found)?;
            }
            partial = Some(Partial::default());
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            return Err(format!("line {at} is neither a key nor a header: {line}"));
        };
        let Some(row) = partial.as_mut() else {
            return Err(format!("line {at} states a key before any [[document]]"));
        };
        assign(row, key.trim(), value.trim(), at)?;
    }
    if let Some(last) = partial {
        finish(last, text.lines().count(), &mut found)?;
    }
    Ok(found)
}

/// A row under construction: every field optional until the row ends.
#[derive(Default)]
struct Partial {
    /// See [`Row::path`].
    path: Option<String>,
    /// See [`Row::page`].
    page: Option<usize>,
    /// See [`Row::session`].
    session: Option<u32>,
    /// See [`Row::reports`].
    reports: Option<Vec<String>>,
    /// See [`Row::ink`].
    ink: Option<Ink>,
    /// See [`Row::why`].
    why: Option<String>,
}

/// Turns a finished [`Partial`] into a [`Row`], or says which field it lacks.
fn finish(partial: Partial, at: usize, into: &mut Vec<Row>) -> Result<(), String> {
    let Partial {
        path: Some(path),
        page: Some(page),
        session: Some(session),
        reports: Some(reports),
        ink: Some(ink),
        why: Some(why),
    } = partial
    else {
        return Err(format!(
            "the row ending at line {at} is missing one of path, page, session, reports, ink, why"
        ));
    };
    into.push(Row {
        path,
        page,
        session,
        reports,
        ink,
        why,
    });
    Ok(())
}

/// Reads one `key = value` line into the row being built.
fn assign(row: &mut Partial, key: &str, value: &str, at: usize) -> Result<(), String> {
    let quoted = || {
        value
            .strip_prefix('"')
            .and_then(|rest| rest.strip_suffix('"'))
            .map(str::to_owned)
            .ok_or_else(|| format!("line {at}'s value is not a quoted string"))
    };
    // Spelled out rather than shared, because the two fields have different types and one
    // closure cannot parse both.
    let unreadable = |what: &str| format!("line {at}'s {what} is not a number");
    match key {
        "path" => once(&mut row.path, quoted()?, key, at),
        "why" => once(&mut row.why, quoted()?, key, at),
        "page" => once(
            &mut row.page,
            value.parse().map_err(|_| unreadable("page"))?,
            key,
            at,
        ),
        "session" => once(
            &mut row.session,
            value.parse().map_err(|_| unreadable("session"))?,
            key,
            at,
        ),
        "reports" => once(&mut row.reports, list(value, at)?, key, at),
        "ink" => once(&mut row.ink, band(value, at)?, key, at),
        other => Err(format!("line {at} states an unknown key `{other}`")),
    }
}

/// Sets a field of the row being built, refusing a field the row has already stated.
///
/// A key stated twice is how a row whose `[[document]]` header was left out reads: its fields
/// land on the row above, and assigning over them would drop that row from the check without a
/// word (review 2346, Q05).
fn once<T>(field: &mut Option<T>, value: T, key: &str, at: usize) -> Result<(), String> {
    if field.is_some() {
        return Err(format!(
            "line {at} states `{key}` a second time in one row; is a [[document]] header missing \
             above it?"
        ));
    }
    *field = Some(value);
    Ok(())
}

/// Reads a `reports` value: a bracketed list of quoted substrings, possibly empty.
fn list(value: &str, at: usize) -> Result<Vec<String>, String> {
    let inner = value
        .strip_prefix('[')
        .and_then(|rest| rest.strip_suffix(']'))
        .ok_or_else(|| format!("line {at}'s reports is not a [list]"))?;
    inner
        .split(',')
        .map(str::trim)
        .filter(|piece| !piece.is_empty())
        .map(|piece| {
            piece
                .strip_prefix('"')
                .and_then(|rest| rest.strip_suffix('"'))
                .map(str::to_owned)
                .ok_or_else(|| format!("line {at} holds an unquoted report"))
        })
        .collect()
}

/// What one document actually does now.
struct Observed {
    /// Every report the interpretation carries, as the page would name them.
    reports: Vec<String>,
    /// The page's ink, or `None` where it did not rasterise.
    ink: Option<f64>,
    /// What the backend said when it would not draw the page, or `None` where it drew.
    ///
    /// Kept rather than discarded because a row may pin the *refusal* — see [`Ink::Refused`]
    /// — and a row that only knew "there is no raster" could not tell a bound firing from a
    /// target that would not size (trap 27: an assertion is only as good as what it excludes).
    refusal: Option<String>,
}

/// Opens, interprets and rasterises one page.
fn observe(path: &Path, page: usize) -> Result<Observed, String> {
    let bytes = std::fs::read(path).map_err(|error| format!("unreadable: {error}"))?;
    let document = Document::open(bytes).map_err(|error| format!("does not open: {error}"))?;
    let pages = pdf_model::Pages::new(&document);
    let index = page.checked_sub(1).ok_or_else(|| "page 0".to_owned())?;
    let page = pages
        .get(index)
        .ok_or_else(|| format!("no page {}", index.saturating_add(1)))?;
    let interpretation = pdf_model::interpret(&document, &page);
    let reports = interpretation
        .unsupported
        .iter()
        .map(|report| format!("{report:?}"))
        .collect();
    // The same scale and budget `open_one` uses, so that a person reproducing a row by hand
    // gets the same picture. 64 MiB is the display list's own target budget.
    let drawn = TargetSpec::for_page(&interpretation.display_list, 1.0, 64 << 20)
        .map_err(|error| error.to_string())
        .and_then(|target| {
            CpuRasterizer::new()
                .rasterize(&interpretation.display_list, target)
                .map_err(|error| error.to_string())
        });
    let (ink, refusal) = match drawn {
        Ok(raster) => (Some(ink(&raster.data)), None),
        Err(said) => (None, Some(said)),
    };
    Ok(Observed {
        reports,
        ink,
        refusal,
    })
}

/// Every report the row expects is present, no report it does not expect is, and the ink is in
/// band.
fn judge(row: &Row, observed: &Observed) -> Vec<String> {
    let mut complaints = Vec::new();
    for wanted in &row.reports {
        if !observed
            .reports
            .iter()
            .any(|report| report.contains(wanted))
        {
            complaints.push(format!(
                "expected a report containing {wanted:?} and got none"
            ));
        }
    }
    for report in &observed.reports {
        if !row.reports.iter().any(|wanted| report.contains(wanted)) {
            complaints.push(format!("unexpected report {report}"));
        }
    }
    match &row.ink {
        Ink::Unpinned => {}
        Ink::Band { low, high } => match observed.ink {
            Some(measured) if measured >= *low && measured <= *high => {}
            Some(measured) => {
                complaints.push(format!(
                    "ink {measured:.3} is outside {low:.3} .. {high:.3}"
                ));
            }
            None => complaints.push(format!(
                "the page did not rasterise: {}",
                observed.refusal.as_deref().unwrap_or("no reason given")
            )),
        },
        Ink::Refused { naming } => match &observed.refusal {
            Some(said) if said.contains(naming.as_str()) => {}
            Some(said) => complaints.push(format!("the refusal {said:?} does not name {naming:?}")),
            None => complaints.push("the page rasterised, where the row pins a refusal".to_owned()),
        },
    }
    complaints
}

/// Fails the gate if this build cannot reach the sandboxed image decoder.
///
/// `CCITTFaxDecode`, `JBIG2Decode` and `JPXDecode` are decoded by a separate program, and Cargo
/// does not build another package's binaries when it tests this one (trap 10). A build without
/// it draws every other image and none of those three, so what follows would be a measurement of
/// the build rather than of the tree — which is exactly what moved the accessibility census's
/// ratchet by nine elements while four rounds read the difference as something else
/// (ADR 0557, trap 16).
#[expect(
    clippy::panic,
    reason = "a gate that cannot decode the images it is measuring must stop rather than \
              print a number about a different program"
)]
fn require_the_sandbox() {
    if let Err(error) = pdf_model::image::sandboxed_decoder() {
        panic!(
            "the sandboxed image decoder is not available, so the counts below would be \
             wrong: {error}"
        );
    }
}

/// The check itself.
///
/// `#[ignore]` for `doc/todo/02`'s reason: it walks documents that are not in the repository
/// and takes seconds rather than milliseconds, so it is a gate line rather than a unit test.
#[test]
#[ignore = "walks the machine-local crawl cache; run it from doc/todo/02's sequence"]
fn every_document_a_round_fixed_is_still_fixed() {
    require_the_sandbox();
    let root = root();
    let list = root.join("doc/checks/fixed-documents.toml");
    let text = std::fs::read_to_string(&list)
        .unwrap_or_else(|error| panic!("{} is readable: {error}", list.display()));
    let rows =
        rows(&text).unwrap_or_else(|error| panic!("{} is well formed: {error}", list.display()));
    assert!(!rows.is_empty(), "the check holds no documents");

    let mut failures = Vec::new();
    let mut absent = 0_usize;
    let mut checked = 0_usize;
    for row in &rows {
        let path = root.join(&row.path);
        if !path.is_file() {
            absent = absent.saturating_add(1);
            continue;
        }
        checked = checked.saturating_add(1);
        match observe(&path, row.page) {
            Ok(observed) => {
                let complaints = judge(row, &observed);
                let ink = observed
                    .ink
                    .map_or_else(|| "-".to_owned(), |value| format!("{value:.3}"));
                println!(
                    "{} p{} ink {ink} reports {} — session {}",
                    row.path,
                    row.page,
                    observed.reports.len(),
                    row.session
                );
                // **The band goes out beside the ink on every run, and not only when the ink is
                // outside it.** A bound printed only on a failure is a bound nobody reads until it
                // has already fired, so a page drifting toward an edge over ten rounds is
                // invisible for all ten (ADR 1075, ADR 1081). The two-unit bands here are narrow
                // enough that the distance is the whole story.
                if let (Ink::Band { low, high }, Some(measured)) = (&row.ink, observed.ink) {
                    gate_ratchet::band(
                        &format!("{} p{} ink", row.path, row.page),
                        measured,
                        *low,
                        *high,
                    );
                }
                if !complaints.is_empty() {
                    println!("{} actual reports: {:#?}", row.path, observed.reports);
                }
                for complaint in complaints {
                    failures.push(format!(
                        "{} p{}: {complaint}\n    {}",
                        row.path, row.page, row.why
                    ));
                }
            }
            Err(error) => {
                failures.push(format!(
                    "{} p{}: {error}\n    {}",
                    row.path, row.page, row.why
                ));
            }
        }
    }

    println!(
        "fixed-documents: {checked} checked, {absent} absent, {} rows",
        rows.len()
    );
    assert!(
        checked > 0,
        "not one of the {} documents is on this machine — `tools/safedocs fetch --download` \
         has not been run here, so this check established nothing",
        rows.len()
    );
    refuse_a_run_the_machine_decided();
    assert!(
        failures.is_empty(),
        "{} failed checks across {checked} documents:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

/// Refuses to judge a run in which the wall clock refused an image decode, after its figures are
/// printed and before anything is asserted of them.
///
/// A decode the machine stalled past `pdf-sandbox`'s wall-clock ceiling leaves its image undrawn
/// for a reason the load decided, so the pages that held it measure the machine and not the tree,
/// and a verdict on them would report a change no commit made (ADR 3133, ADR 3149).
fn refuse_a_run_the_machine_decided() {
    let refused = pdf_model::image::wall_clock_refusals();
    assert!(
        refused == 0,
        "{refused} image decodes in this run were refused by the wall clock, not by their \
         processor budget: the machine stalled the decoder, so the figures above measure the load \
         and are not judged; run it again on a quieter machine (ADR 3149)"
    );
}

#[cfg(test)]
mod tests {
    use super::{Ink, rows};

    /// The parser refuses what it does not understand, which is what makes an appended row
    /// that is subtly wrong fail loudly instead of vanishing.
    #[test]
    fn an_unknown_key_is_an_error_rather_than_a_skipped_line() {
        let text = "[[document]]\npath = \"a.pdf\"\ncolour = \"blue\"\n";
        let error = rows(text).expect_err("an unknown key is refused");
        assert!(error.contains("colour"), "{error}");
    }

    /// A key stated twice in one row is refused by line, rather than replacing the first: the
    /// shape a missing `[[document]]` header leaves, which dropped two rows unseen (review 2346,
    /// Q05).
    #[test]
    fn a_key_stated_twice_in_one_row_is_an_error() {
        let text = "[[document]]\npath = \"a.pdf\"\npage = 1\npath = \"b.pdf\"\n";
        let error = rows(text).expect_err("a repeated key is refused");
        assert!(error.contains("line 4"), "{error}");
        assert!(error.contains("`path`"), "{error}");
    }

    /// A row missing a field is a row nobody can run, and the message says which field.
    #[test]
    fn an_incomplete_row_names_what_it_lacks() {
        let text = "[[document]]\npath = \"a.pdf\"\npage = 1\n";
        let error = rows(text).expect_err("an incomplete row is refused");
        assert!(error.contains("missing"), "{error}");
    }

    #[test]
    fn a_complete_row_parses() {
        let text = "# a comment\n[[document]]\npath = \"a.pdf\"\npage = 1\nsession = 621\n\
                    reports = [\"JBIG2\"]\nink = 1.0 .. 2.0\nwhy = \"because\"\n";
        let parsed = rows(text).expect("a complete row");
        assert_eq!(parsed.len(), 1);
        assert_eq!(parsed[0].reports, vec!["JBIG2".to_owned()]);
        assert_eq!(
            parsed[0].ink,
            Ink::Band {
                low: 1.0,
                high: 2.0,
            }
        );
    }

    /// An empty `ink` is how a row says its fix was about a report rather than about pixels.
    #[test]
    fn an_empty_ink_pins_nothing() {
        let text = "[[document]]\npath = \"a.pdf\"\npage = 1\nsession = 1\nreports = []\n\
                    ink =\nwhy = \"because\"\n";
        let parsed = rows(text).expect("a row with no ink band");
        assert_eq!(parsed[0].ink, Ink::Unpinned);
        assert_eq!(parsed[0].reports, [] as [String; 0]);
    }
}
