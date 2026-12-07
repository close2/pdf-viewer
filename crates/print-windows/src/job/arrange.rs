//! Where each page lands on paper: the scale, the pages per sheet, and the paper each sheet asks
//! for (RFC 0017 section 4.2's `--scale`, `--n-up`, `--paper=auto` and `--tray auto`, ADR 4869).
//!
//! **The arithmetic is not here.** Where a page goes in a cell, and how large, is
//! [`print_job::sheet`]'s, the one the windows' dialogues place their pages by; this module only
//! decides which of its answers a job takes — from the reader's options, else ISO 32000-2 §12.2
//! Table 147, else this program's default — and hands the writer one sheet per piece of paper.

use pdf_model::viewer_preferences::PrintScaling;
use pdf_render::DisplayList;
use print_job::sheet::{PagesPerSheet, Scaling, cell, paper_for_page, placement};
use print_job::ticket::MediaSize;
use print_job::xps::{PlacedPage, SheetToWrite};

use crate::settings::{Chosen, Source};

/// The scale a job draws its pages at, and the sentence the report says about it.
///
/// §12.2, Table 147's `/PrintScaling` is "\[t]he page scaling option that shall be selected when a
/// print dialogue is displayed for this document", and the entry adds: "If the print dialogue is
/// suppressed and its parameters are provided from some other source, this entry nevertheless
/// shall be honoured." A silent job is that case, so the document's entry is the job's default —
/// `None` is [`Scaling::ActualSize`], and `AppDefault` this program's own,
/// [`Scaling::ShrinkToFit`] — and the reader's `--scale` is a selection over it, as a dialogue's
/// would be. Where the document's `/Enforce` names `/PrintScaling` and the reader's level for
/// `OverridePreference` obeys it (`held`, `Event::Printing`'s `scaling_held`, ADR 2840), the
/// document's scale stays and the report says that the option was not taken.
pub(super) fn scaling(
    option: Option<Scaling>,
    document: PrintScaling,
    enforced: bool,
    held: bool,
) -> (Chosen<Scaling>, Option<String>) {
    let stated = match document {
        PrintScaling::NoScaling => Some(Scaling::ActualSize),
        PrintScaling::AppDefault => None,
    };
    if held && enforced {
        let kept = stated.unwrap_or_default();
        let note = option.filter(|asked| *asked != kept).map(|asked| {
            format!(
                "--scale {} not taken: this document enforces its print scaling (ISO 32000-2 \
                 §12.2, Table 147's /Enforce) and your level obeys it, so the pages print at {}",
                word(asked),
                word(kept)
            )
        });
        return (
            Chosen {
                value: Some(kept),
                from: Source::Document,
            },
            note,
        );
    }
    let chosen = crate::settings::choose(option, stated);
    let chosen = Chosen {
        value: Some(chosen.value.unwrap_or_default()),
        from: chosen.from,
    };
    (chosen, None)
}

/// The option's own word for a scale.
pub(super) fn word(scaling: Scaling) -> &'static str {
    match scaling {
        Scaling::ActualSize => "actual",
        Scaling::ShrinkToFit => "shrink",
        Scaling::FitToPage => "fit",
    }
}

/// The paper a job's sheets are.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum SheetPaper {
    /// One paper for every sheet, `width` by `height` points.
    One((f32, f32)),
    /// Each page on paper of its own size, which its sheet asks for (§12.2 Table 147's
    /// `/PickTrayByPDFSize`, `viewer_host::printing::paper_for_page`).
    ByPage,
    /// No paper is known — no `--paper`, and a queue whose paper this tree has no size for, or no
    /// queue: each page is its own sheet at its own size, and the printer places it.
    Unknown,
}

/// Why a job's pages cannot be put on sheets.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Unplaceable(pub(super) String);

/// The sheets `lists` go onto: [`print_job::sheet::cell`] for each page, `per_sheet` to a sheet,
/// in the order the pages were selected.
///
/// # Errors
///
/// [`Unplaceable`] where several pages a sheet are asked for with no one paper to divide — none
/// known, or each page's own — since the grid is a division of one sheet.
pub(super) fn sheets(
    lists: &[&DisplayList],
    paper: SheetPaper,
    scaling: Scaling,
    per_sheet: PagesPerSheet,
) -> Result<Vec<SheetToWrite>, Unplaceable> {
    let paper = match paper {
        SheetPaper::One(paper) => paper,
        SheetPaper::ByPage | SheetPaper::Unknown if per_sheet != PagesPerSheet::One => {
            return Err(Unplaceable(format!(
                "--n-up {} divides one paper into cells, and {}: name the paper with --paper",
                per_sheet.count(),
                if paper == SheetPaper::ByPage {
                    "--paper=auto gives each page paper of its own size"
                } else {
                    "this job knows no paper"
                }
            )));
        }
        SheetPaper::ByPage => {
            return Ok(lists
                .iter()
                .enumerate()
                .map(|(index, list)| {
                    let size = list.page_size;
                    let mut sheet = SheetToWrite::own(index, list);
                    // The page's own paper, turned as the page is; the page lands on it at its
                    // own size, which is §12.5.6.22's "usual case".
                    sheet.size = paper_for_page(size.width, size.height).as_placed();
                    sheet.media = Some(MediaSize::of_sheet(sheet.size.0, sheet.size.1));
                    sheet
                })
                .collect());
        }
        SheetPaper::Unknown => {
            return Ok(lists
                .iter()
                .enumerate()
                .map(|(index, list)| SheetToWrite::own(index, list))
                .collect());
        }
    };
    let mut sheets: Vec<SheetToWrite> = Vec::new();
    for (index, list) in lists.iter().enumerate() {
        let page = (list.page_size.width, list.page_size.height);
        let position = index.checked_rem(per_sheet.count()).unwrap_or(0);
        if position == 0 {
            sheets.push(SheetToWrite {
                size: paper,
                cells: Vec::new(),
                media: None,
            });
        }
        let (Some(at), Some(arranged)) = (
            cell(paper, page, scaling, per_sheet, position),
            placement(paper, page, scaling, per_sheet),
        ) else {
            return Err(Unplaceable(format!(
                "page {} is {page:?} points and the paper {paper:?}: one of them has no extent",
                index.saturating_add(1)
            )));
        };
        if let Some(sheet) = sheets.last_mut() {
            sheet.cells.push(PlacedPage {
                page: index,
                origin: at.origin,
                scale: arranged.page_scale,
            });
        }
    }
    Ok(sheets)
}

#[cfg(test)]
mod tests {
    use super::*;
    use pdf_render::Size;

    fn list(width: f32, height: f32) -> DisplayList {
        DisplayList::new(Size::new(width, height))
    }

    // §12.2, Table 147: "If the print dialogue is suppressed and its parameters are provided from
    // some other source, this entry nevertheless shall be honoured."
    #[test]
    fn a_silent_job_takes_the_documents_print_scaling_unless_the_reader_selects_another() {
        let (stated, _) = scaling(None, PrintScaling::NoScaling, false, false);
        assert_eq!(stated.value, Some(Scaling::ActualSize));
        assert_eq!(stated.from, Source::Document);
        let (program, _) = scaling(None, PrintScaling::AppDefault, false, false);
        assert_eq!(program.value, Some(Scaling::ShrinkToFit));
        let (selected, unheld) = scaling(
            Some(Scaling::FitToPage),
            PrintScaling::NoScaling,
            true,
            false,
        );
        assert_eq!(
            (selected.value, selected.from, unheld),
            (Some(Scaling::FitToPage), Source::Option, None)
        );
        let (enforced, said) = scaling(
            Some(Scaling::FitToPage),
            PrintScaling::NoScaling,
            true,
            true,
        );
        assert_eq!(enforced.value, Some(Scaling::ActualSize));
        assert!(said.is_some_and(|note| note.contains("/Enforce")));
    }

    // Two A5 pages on A4 landscape: the sheet's longer axis is split, each cell is 421 by 595
    // points, and an A5 page (420 by 595) fits it unscaled, centred.
    #[test]
    fn two_pages_a_sheet_share_one_paper_in_cells_left_to_right() {
        let a5 = list(419.528, 595.276);
        let lists = [&a5, &a5, &a5];
        let sheets = sheets(
            &lists,
            SheetPaper::One((841.89, 595.276)),
            Scaling::ShrinkToFit,
            PagesPerSheet::Two,
        )
        .expect("one paper");
        assert_eq!(sheets.len(), 2);
        let first = &sheets[0];
        assert_eq!(first.cells.len(), 2);
        assert_eq!(sheets[1].cells.len(), 1);
        assert!((first.cells[0].scale - 1.0).abs() < 1e-6);
        assert!(first.cells[0].origin.0.abs() < 1.0);
        assert!((first.cells[1].origin.0 - 420.945).abs() < 1.0);
    }

    #[test]
    fn several_pages_a_sheet_need_one_paper() {
        let page = list(612.0, 792.0);
        for paper in [SheetPaper::ByPage, SheetPaper::Unknown] {
            assert!(sheets(&[&page], paper, Scaling::FitToPage, PagesPerSheet::Four).is_err());
        }
    }

    // `/PickTrayByPDFSize`: a landscape page asks for its own paper, turned.
    #[test]
    fn a_page_by_its_own_size_asks_for_its_own_paper() {
        let wide = list(792.0, 612.0);
        let sheets = sheets(
            &[&wide],
            SheetPaper::ByPage,
            Scaling::ShrinkToFit,
            PagesPerSheet::One,
        )
        .expect("one page a sheet");
        assert_eq!(sheets[0].size, (792.0, 612.0));
        assert_eq!(
            sheets[0].media,
            Some(MediaSize::Custom {
                width: 279_400,
                height: 215_900
            })
        );
    }
}
