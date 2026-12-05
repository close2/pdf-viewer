//! A table's grid, as its cells' `/RowSpan` and `/ColSpan` lay it out (ADR 4651).
//!
//! ISO 32000-1:2008 Table 337 describes a `Table` as a two-dimensional layout of rectangular data
//! cells, and its Table 349 makes a cell's `/RowSpan` the number of rows of the enclosing table the
//! cell spans, and `/ColSpan` the number of columns; ISO 32000-2's Tables 384 and 385 repeat both.
//! Part 1 section 7.5 binds table headers to those two tables and section 7.1 binds all real
//! content to clause 14.8, so in both parts a cell that takes a place another cell already holds,
//! or that spans rows its table does not have, is a table those tables do not describe. Part 2
//! section 8.2.5.26 asks more, in words part 1 does not print: that tables, and the row groups
//! `THead`, `TBody` and `TFoot` form, be regular — its notes read regular as an equal number of
//! logical cells in each row after the spans, and cells that do not span row groups. Those two are
//! read for part 2 alone.
//!
//! The grid is filled as ISO 32000-2 §14.8.4.8.3's search and [`crate::structure::TableStack`]
//! fill it: rows in tree order across `THead`, `TBody` and `TFoot`, each cell at the first column
//! of its row no earlier cell's row span still holds. A cell's span is placed whole, so where a
//! column it spans into is held from above, two cells hold one place.

use crate::structure::{Child, StandardType, Tree};
use pdf_syntax::Document;

use super::Unmet;

/// The widest a table's grid is read, in columns: a bound on a `/ColSpan` the document controls.
/// A cell reaching past it is read as reaching to it.
const MAX_COLUMNS: usize = 4096;

/// What a table's grid shows that its standard does not describe.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum TableBreach {
    /// Two cells hold one row and column (ISO 32000-1 Tables 337 and 349).
    #[error("has two cells spanning into one place (ISO 32000-1 Tables 337 and 349)")]
    CellsIntersect,
    /// A cell's `/RowSpan` reaches past the table's last row (ISO 32000-1 Table 349).
    #[error("has a cell whose RowSpan reaches past its last row (ISO 32000-1 Table 349)")]
    SpanPastTable,
    /// Part 2: rows hold different numbers of logical cells (ISO 14289-2 8.2.5.26).
    #[error("is not regular: its rows hold different numbers of cells (ISO 14289-2 8.2.5.26)")]
    Irregular,
    /// Part 2: a cell spans rows of two row groups (ISO 14289-2 8.2.5.26).
    #[error("has a cell spanning two row groups (ISO 14289-2 8.2.5.26)")]
    SpanCrossesRowGroup,
}

/// One open table.
struct Grid {
    /// The walk depth of the `Table` element.
    depth: usize,
    /// The row group being filled: 0 for rows directly in the table, then one more for each
    /// `THead`, `TBody` or `TFoot`.
    group: usize,
    /// How many groups have begun.
    groups: usize,
    /// Each row's group, in order.
    rows: Vec<usize>,
    /// For each column, the first row in which it is free again.
    free_from: Vec<usize>,
    /// The column the next cell of the row being filled is tried at.
    next: usize,
    /// Each placed cell's row, row span and the columns it holds.
    cells: Vec<(usize, usize, usize)>,
    /// Whether a cell was placed where another already was.
    intersect: bool,
}

impl Grid {
    fn new(depth: usize) -> Self {
        Self {
            depth,
            group: 0,
            groups: 0,
            rows: Vec::new(),
            free_from: Vec::new(),
            next: 0,
            cells: Vec::new(),
            intersect: false,
        }
    }

    fn place(&mut self, row_span: usize, column_span: usize) {
        let Some(row) = self.rows.len().checked_sub(1) else {
            return;
        };
        let mut column = self.next;
        while column < MAX_COLUMNS && self.free_from.get(column).is_some_and(|free| *free > row) {
            column = column.saturating_add(1);
        }
        let end = column
            .saturating_add(column_span.max(1))
            .min(MAX_COLUMNS)
            .max(column);
        if self.free_from.len() < end {
            self.free_from.resize(end, 0);
        }
        let until = row.saturating_add(row_span.max(1));
        for free in self.free_from.get_mut(column..end).into_iter().flatten() {
            if *free > row {
                self.intersect = true;
            }
            *free = (*free).max(until);
        }
        self.next = end;
        self.cells
            .push((row, row_span.max(1), end.saturating_sub(column)));
    }

    fn close(self, part: u32, found: &mut impl FnMut(TableBreach)) {
        if self.intersect {
            found(TableBreach::CellsIntersect);
        }
        let rows = self.rows.len();
        // Each row's logical cells, as a difference array over the rows a cell spans.
        let mut width = vec![0_isize; rows.saturating_add(1)];
        for &(row, span, columns) in &self.cells {
            let last = row.saturating_add(span);
            if last > rows {
                found(TableBreach::SpanPastTable);
            }
            let last = last.min(rows);
            // not a repair: `columns` is at most `MAX_COLUMNS`, which an `isize` holds.
            let columns = isize::try_from(columns).unwrap_or(isize::MAX);
            if let Some(at) = width.get_mut(row) {
                *at = at.saturating_add(columns);
            }
            if let Some(at) = width.get_mut(last) {
                *at = at.saturating_sub(columns);
            }
            if part == 2 && self.rows.get(row) != self.rows.get(last.saturating_sub(1)) {
                found(TableBreach::SpanCrossesRowGroup);
            }
        }
        if part == 2 && rows > 1 {
            let mut running = 0_isize;
            let mut first = None;
            for delta in width.iter().take(rows) {
                running = running.saturating_add(*delta);
                if *first.get_or_insert(running) != running {
                    found(TableBreach::Irregular);
                    break;
                }
            }
        }
    }
}

/// Every breach of a table's grid in the document's structure tree, each kind once.
pub(super) fn tables(document: &Document, part: u32, unmet: &mut Vec<Unmet>) {
    let Some(tree) = Tree::of(document) else {
        return;
    };
    let mut found = |breach: TableBreach| {
        let breach = Unmet::Table { breach };
        if !unmet.contains(&breach) {
            unmet.push(breach);
        }
    };
    let mut open: Vec<Grid> = Vec::new();
    for (depth, child) in tree.walk(document).items {
        let Child::Element(element) = child else {
            continue;
        };
        while open.last().is_some_and(|grid| grid.depth >= depth) {
            if let Some(done) = open.pop() {
                done.close(part, &mut found);
            }
        }
        match tree.standard_role(document, &element) {
            Some(StandardType::Table) => open.push(Grid::new(depth)),
            Some(StandardType::TableHead | StandardType::TableBody | StandardType::TableFoot) => {
                if let Some(grid) = open.last_mut()
                    && depth == grid.depth.saturating_add(1)
                {
                    grid.groups = grid.groups.saturating_add(1);
                    grid.group = grid.groups;
                }
            }
            Some(StandardType::TableRow) => {
                if let Some(grid) = open.last_mut() {
                    if depth == grid.depth.saturating_add(1) {
                        grid.group = 0;
                    }
                    grid.rows.push(grid.group);
                    grid.next = 0;
                }
            }
            Some(StandardType::TableHeader | StandardType::TableData) => {
                if let Some(grid) = open.last_mut() {
                    let (row_span, column_span) = tree.cell_span(document, &element);
                    grid.place(row_span, column_span);
                }
            }
            _ => {}
        }
    }
    while let Some(done) = open.pop() {
        done.close(part, &mut found);
    }
}
