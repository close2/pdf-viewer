//! The compute lane's time, priced before the device is asked to spend it (ADR 6469).
//!
//! The lane walks each tile's outline in one invocation, twice — the count and the emit — and
//! runs one invocation per tile row that reads every edge of its tile (`compute.rs`). So on a
//! hardware adapter one tile's time follows its own edges while its rows, and the frame's other
//! tiles, run beside it: one tile of 1 048 576 edges took 1.99 s on the RX 580 where 4 096 tiles of
//! 1 024 took 28 ms. On the software adapter the rows share the processor's threads, and the
//! deposit follows a tile's edges times its rows. The price is therefore **one tile's**, and the
//! bound is asked of each tile alone: a frame is past it when one of its tiles is.
//!
//! A sum over the frame's fills, the form the lane's first design took, prices that second frame
//! at 4 096 times the edges of one small tile and refuses a page of text the device draws in tens
//! of milliseconds. `examples/compute_price.rs` is the measurement and ADR 6469 the fit.
//!
//! **What the price does not see.** An edge that crosses a row costs the deposit a slab where an
//! edge beside the row costs it a comparison: a star whose edges each cross a quarter of the
//! tile's rows costs the RX 580 4.5 µs an edge against the 1.9 µs this price states. The crossings
//! are not known before the outline is flattened, and the price is the one the edges admit; the
//! difference is a factor of about two inside a figure whose bound is a second, and ADR 6469
//! names it.

use std::time::Duration;

/// The compute lane's cost on one class of adapter, raster's processor lane beside it, and the
/// most one tile may be predicted to take.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct TilePrice {
    /// A frame of the lane before any edge: its dispatches, the scan and the readback.
    frame_ns: f64,
    /// One edge of the tile: the count's and the emit's walk of it, and a row's read of it.
    edge_ns: f64,
    /// One edge read by one row, where the adapter runs the rows' invocations in turn.
    edge_row_ns: f64,
    /// One accumulator cell, `(width + 1) · height` of them a tile.
    cell_ns: f64,
    /// Raster's processor lane on the same tile: a frame before any edge, and one edge flattened
    /// and walked.
    processor_frame_ns: f64,
    processor_edge_ns: f64,
    /// The bound as configured ([`Options::max_tile_time`](crate::startup::Options::max_tile_time)).
    bound: Duration,
}

impl TilePrice {
    /// The RX 580's least-squares fit over six series (ADR 6469): the edges of one tile, rows
    /// moved, cells moved, tiles side by side and curves halved to the depth cap.
    const HARDWARE: Self = Self {
        frame_ns: 900_000.0,
        edge_ns: 1_850.0,
        edge_row_ns: 0.225,
        cell_ns: 2.11,
        processor_frame_ns: PROCESSOR_FRAME_NS,
        processor_edge_ns: PROCESSOR_EDGE_NS,
        bound: Duration::ZERO,
    };

    /// llvmpipe's fit over the same series, on a host whose other work made it the noisier of the
    /// two (ADR 6469).
    const SOFTWARE: Self = Self {
        frame_ns: 37_900_000.0,
        edge_ns: 566.0,
        edge_row_ns: 6.14,
        cell_ns: 44.8,
        processor_frame_ns: PROCESSOR_FRAME_NS,
        processor_edge_ns: PROCESSOR_EDGE_NS,
        bound: Duration::ZERO,
    };

    /// The price for an adapter that is a software rasteriser or is not, with `bound` the most
    /// one tile may be predicted to take.
    pub(crate) fn of(software: bool, bound: Duration) -> Self {
        let class = if software {
            Self::SOFTWARE
        } else {
            Self::HARDWARE
        };
        Self { bound, ..class }
    }

    /// The bound this price was made with, for a refusal to name.
    pub(crate) fn bound(&self) -> Duration {
        self.bound
    }

    /// The most edges a tile of `width` × `height` may hold and be predicted inside the bound —
    /// zero where the lane's own frame and the tile's cells already pass it.
    #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // a positive quotient,
    // floored, and a saturating cast is the right answer for one past `u64`
    pub(crate) fn most_edges(&self, width: u32, height: u32) -> u64 {
        let rows = f64::from(height);
        let cells = (f64::from(width) + 1.0) * rows;
        let room = self.bound.as_secs_f64() * 1e9 - self.frame_ns - cells * self.cell_ns;
        if room <= 0.0 {
            return 0;
        }
        (room / (self.edge_ns + rows * self.edge_row_ns)).floor() as u64
    }

    /// Whether raster's processor lane is predicted to draw a tile of `width` × `height` sooner
    /// than the device, for a tile whose edges passed [`TilePrice::most_edges`]. The two prices
    /// are lines in the edges and the processor's is the shallower, so the comparison at the
    /// first edge past the device's bound holds for every count beyond it.
    #[expect(clippy::cast_precision_loss)] // an edge count compared in nanoseconds
    pub(crate) fn processor_sooner_past(&self, width: u32, height: u32) -> bool {
        let edges = self.most_edges(width, height).saturating_add(1) as f64;
        let rows = f64::from(height);
        let cells = (f64::from(width) + 1.0) * rows;
        let device =
            self.frame_ns + edges * (self.edge_ns + rows * self.edge_row_ns) + cells * self.cell_ns;
        let processor = self.processor_frame_ns + edges * self.processor_edge_ns;
        processor < device
    }
}

/// Raster's processor lane on one tile, fitted on the RX 580's host over the series whose edges
/// cross few rows (ADR 6469): a frame before any edge, and an edge flattened and walked. A star's
/// edges, each crossing a quarter of the tile's rows, cost it 9.7 µs an edge, where the device
/// takes 4.5: the processor's time follows the rows an edge crosses, which no count before the
/// flattening states.
const PROCESSOR_FRAME_NS: f64 = 5_000_000.0;
const PROCESSOR_EDGE_NS: f64 = 110.0;

#[cfg(test)]
mod tests {
    use super::*;

    const SECOND: Duration = Duration::from_secs(1);

    /// The bound in edges for the arches' tile on the RX 580's fit falls between the two counts
    /// measured either side of a second: 442 196 edges drawn in 0.98 s, 920 090 in 2.03 s.
    #[test]
    fn the_hardware_bound_falls_between_the_counts_measured_either_side_of_it() {
        let most = TilePrice::of(false, SECOND).most_edges(2048, 1024);
        assert!(most > 442_196 && most < 920_090, "{most}");
    }

    /// A tile whose cells alone pass the bound may hold no edge at all.
    #[test]
    fn cells_past_the_bound_leave_no_edge() {
        let price = TilePrice::of(true, Duration::from_millis(1));
        assert_eq!(price.most_edges(16, 16), 0);
    }

    /// The device's price rises faster in the edges than the processor's on both classes, which
    /// is what makes one comparison at the bound hold for every count past it.
    #[test]
    fn the_processor_is_the_shallower_line_on_both_adapters() {
        for software in [false, true] {
            let price = TilePrice::of(software, SECOND);
            assert!(price.processor_edge_ns < price.edge_ns, "{software}");
            assert!(price.processor_sooner_past(500, 500), "{software}");
        }
    }
}
