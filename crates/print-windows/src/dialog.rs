//! `--choose`: what the system's print dialog is given and what its answer means (RFC 0017
//! section 4.3, ADR 4541).
//!
//! `PrintDlgEx` is handed the printer, a `DEVMODE` seeded with the job's settings and the pages to
//! offer; it answers with a printer, a `DEVMODE`, and either every page or the reader's ranges.
//! Everything that is not a Windows call is here, in plain Rust: the `DEVNAMES` block's layout,
//! the ranges in both directions, and which source each reported setting came from.

use print_job::ticket::{Ticket, Tray};

use crate::devmode::{Devmode, Seed};

/// What the dialog is opened with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Request {
    /// The printer selected when it opens: the one named, else the default.
    pub printer: String,
    /// The settings it offers, written over that printer's own `DEVMODE`.
    pub seed: Seed,
    /// The tray it offers, as a print ticket stating only that bin ([`tray_ticket`]), which the
    /// printer's driver converts into the `DEVMODE` the seed is written over (ADR 4974); `None`
    /// opens on the printer's own.
    pub tray_ticket: Option<String>,
    /// The document's page count: the dialog's `nMaxPage`.
    pub pages: u32,
    /// The ranges it offers, one-based and inclusive, already inside `1..=pages`; empty offers
    /// every page.
    pub ranges: Vec<(u32, u32)>,
}

/// The reader's answer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Answer {
    /// Cancel, or Apply followed by Cancel: nothing is printed (RFC 0017 section 4.2's status 8).
    Cancelled,
    /// Print.
    Print(Choice),
}

/// What the reader chose under Print.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Choice {
    /// The printer (`DEVNAMES`' device).
    pub printer: String,
    /// The whole `DEVMODE` the dialog returned, its driver's private part included: what the
    /// job's ticket is converted from.
    pub devmode: Vec<u8>,
    /// Its device-independent members.
    pub fields: Devmode,
    /// The ranges, one-based and inclusive, where the reader chose Pages; `None` for All.
    pub ranges: Option<Vec<(u32, u32)>>,
    /// `DeviceCapabilities`' `DC_ENUMRESOLUTIONS` for the printer chosen.
    pub resolutions: Vec<(i32, i32)>,
}

/// A print ticket stating `tray` and nothing else, for the driver to convert into the `DEVMODE`
/// the dialog opens on (ADR 4974): `DEVMODE`'s `dmDefaultSource` takes a `DMBIN_` number, or a
/// driver's own from 256 up, and no document states which of those a Print Schema bin is, so the
/// driver that states both is asked rather than a table written here.
#[must_use]
pub fn tray_ticket(tray: &Tray) -> String {
    Ticket {
        tray: Some(tray.clone()),
        ..Ticket::default()
    }
    .markup()
}

/// How many ranges the dialog's buffer holds (`nMaxPageRanges`); a reader typing more is told so by
/// the dialog itself.
pub const MAX_RANGES: usize = 64;

/// The ranges to offer the dialog: each one-based range cut to `1..=pages`, those left empty
/// dropped, at most [`MAX_RANGES`]. An empty answer offers every page.
#[must_use]
pub fn offered_ranges(ranges: Option<&[(usize, usize)]>, pages: u32) -> Vec<(u32, u32)> {
    let Some(ranges) = ranges else {
        return Vec::new();
    };
    ranges
        .iter()
        .filter_map(|&(first, last)| {
            let first = u32::try_from(first).ok()?.max(1);
            let last = u32::try_from(last).unwrap_or(u32::MAX).min(pages);
            (first <= last).then_some((first, last))
        })
        .take(MAX_RANGES)
        .collect()
}

/// The dialog's answer as the job's one-based ranges: `None` (every page) where the reader chose
/// All, else each range the dialog returned, as given.
#[must_use]
pub fn chosen_ranges(ranges: Option<&[(u32, u32)]>) -> Option<Vec<(usize, usize)>> {
    ranges.map(|ranges| {
        ranges
            .iter()
            .filter_map(|&(first, last)| {
                Some((usize::try_from(first).ok()?, usize::try_from(last).ok()?))
            })
            .collect()
    })
}

/// A `DEVNAMES` block naming `printer` on `port` with `driver`, as `commdlg.h` lays it out: four
/// 16-bit offsets, counted in characters from the block's start — the driver's, the device's,
/// the port's, and `wDefault` — then the three strings, each terminated. `None` where the block
/// would pass the 65 535 characters a 16-bit offset reaches.
#[must_use]
pub fn devnames(driver: &str, printer: &str, port: &str) -> Option<Vec<u16>> {
    const HEADER: usize = 4;
    let mut block = vec![0_u16; HEADER];
    let mut offsets = [0_u16; 3];
    for (slot, text) in offsets.iter_mut().zip([driver, printer, port]) {
        *slot = u16::try_from(block.len()).ok()?;
        block.extend(text.encode_utf16());
        block.push(0);
    }
    u16::try_from(block.len()).ok()?;
    block[..3].copy_from_slice(&offsets);
    Some(block)
}

/// One of the three names in a `DEVNAMES` block the dialog returned — `slot` 0 the driver, 1 the
/// device, 2 the port — the terminated string at that slot's offset. `None` for another slot, an
/// offset outside the block, or a name that is not UTF-16.
#[must_use]
pub fn devnames_entry(block: &[u16], slot: usize) -> Option<String> {
    if slot > 2 {
        return None;
    }
    let at = usize::from(*block.get(slot)?);
    let rest = block.get(at..)?;
    let end = rest.iter().position(|unit| *unit == 0)?;
    String::from_utf16(&rest[..end]).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_offered_ranges_are_inside_the_document() {
        assert_eq!(offered_ranges(None, 9), Vec::<(u32, u32)>::new());
        assert_eq!(
            offered_ranges(Some(&[(1, 3), (7, 20), (12, 14)]), 9),
            vec![(1, 3), (7, 9)]
        );
        let many: Vec<(usize, usize)> = (1..=100).map(|page| (page, page)).collect();
        assert_eq!(offered_ranges(Some(&many), 100).len(), MAX_RANGES);
    }

    #[test]
    fn all_is_every_page_and_pages_are_the_readers_ranges() {
        assert_eq!(chosen_ranges(None), None);
        assert_eq!(
            chosen_ranges(Some(&[(2, 4), (9, 9)])),
            Some(vec![(2, 4), (9, 9)])
        );
    }

    #[test]
    fn a_devnames_block_names_the_device_at_its_offset() {
        let Some(block) = devnames("Microsoft Print To PDF", "Office", "PORTPROMPT:") else {
            unreachable!("three short names fit")
        };
        assert_eq!(block[0], 4);
        assert_eq!(
            usize::from(block[1]),
            4 + "Microsoft Print To PDF".len() + 1
        );
        assert_eq!(
            usize::from(block[2]),
            usize::from(block[1]) + "Office".len() + 1
        );
        assert_eq!(block[3], 0);
        assert_eq!(devnames_entry(&block, 1).as_deref(), Some("Office"));
        assert_eq!(devnames_entry(&block, 2).as_deref(), Some("PORTPROMPT:"));
        assert_eq!(devnames_entry(&block, 3), None);
        assert_eq!(devnames_entry(&[4, 99, 0, 0], 1), None);
        assert_eq!(devnames("", &"x".repeat(70_000), ""), None);
    }
}
