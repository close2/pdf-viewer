//! Check 3's Windows half for a sheet of several pages (ADR 4869, ADR 4950): the oracle's drawing
//! of each page laid at its cell, against the printed sheet, one cell at a time.
//!
//! A sheet a print system wrote is one page with no trace of the pages on it, so the question
//! "did each page land in its cell at the scale the sheet states" is put to the pixels: each page
//! is drawn by the oracle at the size its cell states ([`crate::sheet::Cell::extent`]) and laid at
//! its corner on white paper, and each cell's rectangle of the printed sheet is compared with the
//! same rectangle of that drawing. A page drawn in the wrong cell, shifted inside its own, or at
//! another scale puts different marks under the rectangle, and its structural similarity falls;
//! the comparison is cell by cell so that a sheet whose other cells hold does not average one
//! cell's failure away. The band is [`SIMILAR`], the one check 3's Windows half holds a printed
//! page to.

use pdf_render::{Raster, RasterFormat};

use crate::check::CheckError;
use crate::sheet::Cell;

/// The structural similarity a printed page, or one cell of a printed sheet, must reach. A bound
/// chosen as evidence, not derived: the page was drawn by Windows' XPS consumer and its PDF driver,
/// then by this tree, and ADR 4428 makes a disagreement a question about the consumer (ADR 4528
/// point 3).
pub const SIMILAR: f64 = 0.9;

/// How far below paper, in eight-bit levels in some channel, a pixel is to count as inked, and the
/// share of the original's inked pixels a printed page must ink too. Evidence, not derived, as
/// [`SIMILAR`] is: a line that printed nowhere moves a whole page's similarity by less than its
/// bound — a gradient brush placed in the wrong space printed a pattern-filled line transparent and
/// passed it (ADR 4840) — while a line printed in place inks nearly every pixel the original does,
/// its anti-aliased edge aside. A cell of a sheet is the same case at a smaller size: a sparse page
/// laid off its cell leaves white under white, which similarity alone reads as kept (ADR 4950).
pub const INK_LEVELS: u8 = 32;
/// See [`INK_LEVELS`].
pub const INK_KEPT: f64 = 0.5;

/// One page as the oracle drew it at the size it lands, and the cell it lands in.
#[derive(Debug, Clone)]
pub struct Placed {
    /// The page drawn at its cell's extent, at the sheet's resolution.
    pub raster: Raster,
    /// Where it lands, in points from the paper's lower-left corner.
    pub cell: Cell,
}

/// One cell of a printed sheet against the oracle's.
#[derive(Debug, Clone, PartialEq)]
pub struct CellReading {
    /// Which cell, counted from zero in the order the sheet fills them.
    pub index: usize,
    /// The cell's rectangle on the raster: left, top, width, height, in pixels.
    pub pixels: (u32, u32, u32, u32),
    /// Structural similarity of the printed rectangle to the oracle's.
    pub similarity: f64,
    /// Pixels the oracle inks in the rectangle ([`INK_LEVELS`]).
    pub inked: u64,
    /// How many of those the printed rectangle inks too.
    pub kept: u64,
}

impl CellReading {
    /// The share of the oracle's inked pixels the printed cell inks; all of none.
    #[must_use]
    #[expect(
        clippy::cast_precision_loss,
        reason = "pixel counts of one sheet, far below 2^52"
    )]
    pub fn ink_kept(&self) -> f64 {
        if self.inked == 0 {
            1.0
        } else {
            self.kept as f64 / self.inked as f64
        }
    }

    /// Whether the cell reaches [`SIMILAR`] and keeps [`INK_KEPT`] of the oracle's ink.
    #[must_use]
    pub fn holds(&self) -> bool {
        self.similarity >= SIMILAR && self.ink_kept() >= INK_KEPT
    }
}

/// The oracle's sheet: white paper `paper` points large at `pixels_per_point`, each page's raster
/// laid with its lower-left corner at its cell's origin. A page reaching past the paper is cut at
/// its edge, as paper would cut it.
#[must_use]
pub fn oracle_sheet(paper: (f32, f32), pixels_per_point: f32, pages: &[Placed]) -> Raster {
    let width = whole(paper.0 * pixels_per_point);
    let height = whole(paper.1 * pixels_per_point);
    let mut sheet = Raster {
        width,
        height,
        format: RasterFormat::Rgba8,
        data: vec![255; byte(height, width, 0)],
    };
    for page in pages {
        let (left, top, _, _) = rectangle(page.cell, paper.1, pixels_per_point, &sheet);
        for row in 0..page.raster.height {
            let y = top.saturating_add(row);
            if y >= sheet.height {
                break;
            }
            let columns = page.raster.width.min(sheet.width.saturating_sub(left));
            let from = byte(row, page.raster.width, 0);
            let to = byte(y, sheet.width, left);
            let length = byte(0, 0, columns);
            if let (Some(source), Some(target)) = (
                page.raster.data.get(from..from.saturating_add(length)),
                sheet.data.get_mut(to..to.saturating_add(length)),
            ) {
                target.copy_from_slice(source);
            }
        }
    }
    sheet
}

/// Each cell's rectangle of `printed` against the same rectangle of `oracle`, two rasters of one
/// sheet `paper_height` points tall at `pixels_per_point`.
///
/// # Errors
///
/// [`CheckError::Compare`] where the two rasters are not the same size, or a cell's rectangle is
/// too small to compare.
pub fn cells_compared(
    printed: &Raster,
    oracle: &Raster,
    cells: &[Cell],
    paper_height: f32,
    pixels_per_point: f32,
) -> Result<Vec<CellReading>, CheckError> {
    if (printed.width, printed.height) != (oracle.width, oracle.height) {
        return Err(CheckError::Compare(format!(
            "the printed sheet is {}x{} pixels and the oracle's {}x{}",
            printed.width, printed.height, oracle.width, oracle.height
        )));
    }
    cells
        .iter()
        .enumerate()
        .map(|(index, &cell)| {
            let pixels = rectangle(cell, paper_height, pixels_per_point, oracle);
            let (printed, oracle) = (cut(printed, pixels), cut(oracle, pixels));
            let comparison = raster_compare::compare(&printed, &oracle)
                .map_err(|error| CheckError::Compare(format!("cell {index}: {error}")))?;
            let (inked, kept) = ink(&oracle, &printed);
            Ok(CellReading {
                index,
                pixels,
                similarity: comparison.structural_similarity,
                inked,
                kept,
            })
        })
        .collect()
}

/// The pixels `oracle` inks ([`INK_LEVELS`] below paper in some channel), and how many of them
/// `printed` inks too.
fn ink(oracle: &Raster, printed: &Raster) -> (u64, u64) {
    let inked = |pixel: &[u8; 4]| pixel.iter().take(3).any(|&level| level < 255 - INK_LEVELS);
    let mut counts = (0_u64, 0_u64);
    for (want, got) in oracle
        .data
        .as_chunks::<4>()
        .0
        .iter()
        .zip(printed.data.as_chunks::<4>().0)
    {
        if inked(want) {
            counts.0 = counts.0.saturating_add(1);
            counts.1 = counts.1.saturating_add(u64::from(inked(got)));
        }
    }
    counts
}

/// A cell's rectangle on `raster`, whose origin is its top-left corner, held inside it: the paper's
/// origin is its lower-left corner, so the cell's top edge is its origin's height plus its extent
/// below the paper's top.
fn rectangle(
    cell: Cell,
    paper_height: f32,
    pixels_per_point: f32,
    raster: &Raster,
) -> (u32, u32, u32, u32) {
    let left = whole(cell.origin.0 * pixels_per_point).min(raster.width);
    let top =
        whole((paper_height - cell.origin.1 - cell.extent.1) * pixels_per_point).min(raster.height);
    let width = whole(cell.extent.0 * pixels_per_point).min(raster.width.saturating_sub(left));
    let height = whole(cell.extent.1 * pixels_per_point).min(raster.height.saturating_sub(top));
    (left, top, width, height)
}

/// The rectangle `(left, top, width, height)` of `raster`, which [`rectangle`] has held inside it.
fn cut(raster: &Raster, (left, top, width, height): (u32, u32, u32, u32)) -> Raster {
    let mut data = Vec::with_capacity(byte(height, width, 0));
    for row in top..top.saturating_add(height) {
        let from = byte(row, raster.width, left);
        data.extend_from_slice(
            raster
                .data
                .get(from..from.saturating_add(byte(0, 0, width)))
                .unwrap_or_default(),
        );
    }
    Raster {
        width,
        height,
        format: raster.format,
        data,
    }
}

/// A length in pixels as a whole count, the nearest, never below zero.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "rounded first, and clamped to `pdf_render::MAX_EXTENT`, the most pixels a raster's \
              side may hold, which a u32 holds exactly"
)]
fn whole(pixels: f32) -> u32 {
    pixels.round().clamp(0.0, 16_777_216.0) as u32
}

/// The byte at which pixel `column` of row `row` starts, in a raster `width` pixels wide of four
/// bytes a pixel. Saturating: a sheet is some millions of bytes, and a slice taken past the end of
/// one is refused by `get` rather than wrapped into it.
fn byte(row: u32, width: u32, column: u32) -> usize {
    to_usize(row)
        .saturating_mul(to_usize(width))
        .saturating_add(to_usize(column))
        .saturating_mul(4)
}

/// A pixel count as an index; a `u32` always fits the `usize` of the targets this tree builds.
fn to_usize(value: u32) -> usize {
    usize::try_from(value).unwrap_or(usize::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sheet::{PagesPerSheet, Scaling, cell};

    /// A page's drawing with marks in no repeating order — blocks of four pixels, each dark or
    /// light by a hash of its place and the page's `seed` — so that a shift by any whole number of
    /// blocks puts different marks under a rectangle.
    fn marked(width: u32, height: u32, seed: u32) -> Raster {
        let mut data = Vec::with_capacity(byte(height, width, 0));
        for y in 0..height {
            for x in 0..width {
                let block =
                    (x / 4).wrapping_mul(73_856_093) ^ (y / 4).wrapping_mul(19_349_663) ^ seed;
                let level = if block.wrapping_mul(2_654_435_761) >> 31 == 0 {
                    30
                } else {
                    230
                };
                data.extend_from_slice(&[level, level, level, 255]);
            }
        }
        Raster {
            width,
            height,
            format: RasterFormat::Rgba8,
            data,
        }
    }

    /// Two pages, one tall and one wide, two to a sheet of 200 by 400 points at `fit`, each drawn
    /// at its cell's extent: the arrangement `sheet::cell` states, and what each was drawn at.
    fn two_up() -> ((f32, f32), Vec<Placed>) {
        let paper = (200.0, 400.0);
        let placed = [(100.0, 140.0, 1), (140.0, 100.0, 2)]
            .into_iter()
            .enumerate()
            .map(|(index, (width, height, seed))| {
                let cell = cell(
                    paper,
                    (width, height),
                    Scaling::FitToPage,
                    PagesPerSheet::Two,
                    index,
                )
                .unwrap_or_else(|| panic!("page {index} has a cell"));
                Placed {
                    raster: marked(whole(cell.extent.0), whole(cell.extent.1), seed),
                    cell,
                }
            })
            .collect();
        (paper, placed)
    }

    fn readings(printed: &[Placed], oracle: &[Placed], paper: (f32, f32)) -> Vec<CellReading> {
        let cells: Vec<Cell> = oracle.iter().map(|page| page.cell).collect();
        cells_compared(
            &oracle_sheet(paper, 1.0, printed),
            &oracle_sheet(paper, 1.0, oracle),
            &cells,
            paper.1,
            1.0,
        )
        .expect("one sheet's size")
    }

    #[test]
    fn a_sheet_printed_as_arranged_holds_in_every_cell() {
        let (paper, placed) = two_up();
        let read = readings(&placed, &placed, paper);
        assert_eq!(read.len(), 2);
        assert!(read.iter().all(CellReading::holds), "{read:?}");
        // The cells are the two halves of the tall sheet, the first on top.
        assert!(read[0].pixels.1 < read[1].pixels.1, "{read:?}");
    }

    /// The deliberately misplaced cell: the second page laid 24 points to the right of where its
    /// cell puts it, then at four fifths of its scale, then in the first page's cell. Each fails
    /// that cell and only that cell.
    #[test]
    fn a_page_out_of_its_cell_or_at_another_scale_fails_that_cell() {
        let (paper, placed) = two_up();
        let shifted = {
            let mut pages = placed.clone();
            pages[1].cell.origin.0 += 24.0;
            pages
        };
        let smaller = {
            let mut pages = placed.clone();
            let cell = &mut pages[1].cell;
            cell.extent = (cell.extent.0 * 0.8, cell.extent.1 * 0.8);
            pages[1].raster = marked(whole(cell.extent.0), whole(cell.extent.1), 2);
            pages
        };
        let swapped = {
            let mut pages = placed.clone();
            pages[1].cell.origin = pages[0].cell.origin;
            pages[0].cell.origin = placed[1].cell.origin;
            pages
        };
        for (what, printed) in [
            ("shifted", shifted),
            ("smaller", smaller),
            ("swapped", swapped),
        ] {
            let read = readings(&printed, &placed, paper);
            assert!(!read[1].holds(), "{what}: {read:?}");
            if what != "swapped" {
                assert!(read[0].holds(), "{what}: {read:?}");
            }
        }
    }

    /// A sparse page — one dark bar on white, as a page of a line of text is — laid off its cell
    /// leaves mostly white under white, which similarity reads as near the same; the ink it does not
    /// keep is what fails the cell.
    #[test]
    fn a_sparse_page_off_its_cell_fails_by_the_ink_it_does_not_keep() {
        let (paper, mut placed) = two_up();
        for page in &mut placed {
            let (width, height) = (page.raster.width, page.raster.height);
            page.raster.data = vec![255; to_usize(width) * to_usize(height) * 4];
            for y in height / 2..height / 2 + 6 {
                for x in width / 4..width * 3 / 4 {
                    let at = (to_usize(y) * to_usize(width) + to_usize(x)) * 4;
                    if let Some(pixel) = page.raster.data.get_mut(at..at + 3) {
                        pixel.fill(0);
                    }
                }
            }
        }
        let mut shifted = placed.clone();
        shifted[1].cell.origin.1 += 30.0;
        let read = readings(&shifted, &placed, paper);
        assert!(read[0].holds(), "{read:?}");
        assert!(
            !read[1].holds() && read[1].ink_kept() < INK_KEPT,
            "{read:?}"
        );
    }

    #[test]
    fn rasters_of_two_sizes_are_not_compared() {
        let (paper, placed) = two_up();
        let cells: Vec<Cell> = placed.iter().map(|page| page.cell).collect();
        let sheet = oracle_sheet(paper, 1.0, &placed);
        let finer = oracle_sheet(paper, 2.0, &placed);
        assert!(matches!(
            cells_compared(&sheet, &finer, &cells, paper.1, 1.0),
            Err(CheckError::Compare(_))
        ));
    }
}
