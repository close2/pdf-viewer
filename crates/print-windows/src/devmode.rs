//! A `DEVMODE`'s device-independent members as plain numbers, and what a job takes from them
//! (ADRs 4541 and 4545).
//!
//! The print dialog answers with a `DEVMODE` (RFC 0017 section 4.3), and a queue states its
//! defaults in one. [`Devmode`] mirrors the members this crate reads or seeds — the numbers
//! `wingdi.h` defines, copied in and out by the `abi` module — so that every decision about them is
//! ordinary Rust, tested on any system: which settings the reader chose ([`Devmode::settings`]),
//! what the dialog is offered ([`Devmode::seed`]), and the resolution fallback regions are drawn at
//! ([`fallback_dpi`]).
//!
//! The whole `DEVMODE`, its driver's private part included, is what the job's ticket is converted
//! from (`PTConvertDevModeToPrintTicket`, ADR 4541), so a choice the reader made on a driver's own
//! page — a tray, a colour mode — reaches the queue even though nothing here names it.

use crate::{Duplex, Paper};

/// `dmFields`' bit for `dmPaperSize` (`DM_PAPERSIZE`).
pub const DM_PAPERSIZE: u32 = 0x0000_0002;
/// `dmFields`' bit for `dmCopies` (`DM_COPIES`).
pub const DM_COPIES: u32 = 0x0000_0100;
/// `dmFields`' bit for `dmPrintQuality` (`DM_PRINTQUALITY`).
pub const DM_PRINTQUALITY: u32 = 0x0000_0400;
/// `dmFields`' bit for `dmDuplex` (`DM_DUPLEX`).
pub const DM_DUPLEX: u32 = 0x0000_1000;
/// `dmFields`' bit for `dmYResolution` (`DM_YRESOLUTION`).
pub const DM_YRESOLUTION: u32 = 0x0000_2000;
/// `dmFields`' bit for `dmCollate` (`DM_COLLATE`).
pub const DM_COLLATE: u32 = 0x0000_8000;

/// `dmDuplex`: one side (`DMDUP_SIMPLEX`).
pub const DMDUP_SIMPLEX: i16 = 1;
/// `dmDuplex`: two sides, turned on the long edge (`DMDUP_VERTICAL`).
pub const DMDUP_VERTICAL: i16 = 2;
/// `dmDuplex`: two sides, turned on the short edge (`DMDUP_HORIZONTAL`).
pub const DMDUP_HORIZONTAL: i16 = 3;

/// `dmPaperSize`: Letter (`DMPAPER_LETTER`).
pub const DMPAPER_LETTER: i16 = 1;
/// `dmPaperSize`: Tabloid (`DMPAPER_TABLOID`).
pub const DMPAPER_TABLOID: i16 = 3;
/// `dmPaperSize`: Legal (`DMPAPER_LEGAL`).
pub const DMPAPER_LEGAL: i16 = 5;
/// `dmPaperSize`: A3 (`DMPAPER_A3`).
pub const DMPAPER_A3: i16 = 8;
/// `dmPaperSize`: A4 (`DMPAPER_A4`).
pub const DMPAPER_A4: i16 = 9;
/// `dmPaperSize`: A5 (`DMPAPER_A5`).
pub const DMPAPER_A5: i16 = 11;

/// The resolutions a fallback region is drawn at are held inside: RFC 0017 section 4.2's `--dpi`
/// row, "otherwise the printer's, clamped 150–600".
pub const DPI_RANGE: std::ops::RangeInclusive<f32> = 150.0..=600.0;

/// The members of a `DEVMODEW` this crate reads or seeds, as `wingdi.h` numbers them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Devmode {
    /// `dmFields`: which of the members below the driver states.
    pub fields: u32,
    /// `dmPaperSize`, a `DMPAPER_*` number.
    pub paper: i16,
    /// `dmCopies`.
    pub copies: i16,
    /// `dmPrintQuality`: dots per inch where positive, a `DMRES_*` level where negative.
    pub print_quality: i16,
    /// `dmYResolution`, dots per inch.
    pub y_resolution: i16,
    /// `dmDuplex`, a `DMDUP_*` number.
    pub duplex: i16,
    /// `dmCollate`: `DMCOLLATE_TRUE` (1) or `DMCOLLATE_FALSE` (0).
    pub collate: i16,
}

/// A paper a `DEVMODE` states: one of the six this crate names, or another `DMPAPER_*` number,
/// which a report says by its number.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PaperSize {
    /// One of `--paper`'s six.
    Named(Paper),
    /// Any other `DMPAPER_*` number, or a driver's own above `DMPAPER_USER`.
    Other(i16),
}

impl std::fmt::Display for PaperSize {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Named(paper) => write!(formatter, "{paper:?}"),
            Self::Other(number) => write!(formatter, "DMPAPER {number}"),
        }
    }
}

/// What a `DEVMODE` states of the settings a job reports, each `None` where `dmFields` is silent.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Settings {
    /// `dmCopies`, where at least one.
    pub copies: Option<u32>,
    /// `dmCollate`.
    pub collate: Option<bool>,
    /// `dmDuplex`, where it is one of the three values `wingdi.h` defines.
    pub duplex: Option<Duplex>,
    /// `dmPaperSize`.
    pub paper: Option<PaperSize>,
}

/// What a job offers the dialog to start from: RFC 0017 section 4.3's options, else Table 147.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Seed {
    /// Copies to offer.
    pub copies: Option<u32>,
    /// Collation to offer.
    pub collate: Option<bool>,
    /// The sides to offer.
    pub duplex: Option<Duplex>,
    /// The paper to offer.
    pub paper: Option<Paper>,
}

impl Devmode {
    /// Whether `dmFields` states `bit`.
    fn states(self, bit: u32) -> bool {
        self.fields & bit != 0
    }

    /// The settings this `DEVMODE` states.
    #[must_use]
    pub fn settings(&self) -> Settings {
        Settings {
            copies: self
                .states(DM_COPIES)
                .then(|| u32::try_from(self.copies).ok().filter(|copies| *copies > 0))
                .flatten(),
            collate: self.states(DM_COLLATE).then_some(self.collate != 0),
            duplex: self
                .states(DM_DUPLEX)
                .then_some(match self.duplex {
                    DMDUP_SIMPLEX => Some(Duplex::Simplex),
                    DMDUP_VERTICAL => Some(Duplex::FlipLongEdge),
                    DMDUP_HORIZONTAL => Some(Duplex::FlipShortEdge),
                    _ => None,
                })
                .flatten(),
            paper: self.states(DM_PAPERSIZE).then(|| paper_size(self.paper)),
        }
    }

    /// The dialog's starting point: `seed`'s settings written over the queue's own, each with its
    /// `dmFields` bit. A count too large for `dmCopies` is offered as `dmCopies`' largest; the
    /// driver then validates every member (`DocumentProperties` with `DM_IN_BUFFER`).
    pub fn seed(&mut self, seed: &Seed) {
        if let Some(copies) = seed.copies {
            self.copies = i16::try_from(copies).unwrap_or(i16::MAX);
            self.fields |= DM_COPIES;
        }
        if let Some(collate) = seed.collate {
            self.collate = i16::from(collate);
            self.fields |= DM_COLLATE;
        }
        if let Some(duplex) = seed.duplex {
            self.duplex = match duplex {
                Duplex::Simplex => DMDUP_SIMPLEX,
                Duplex::FlipLongEdge => DMDUP_VERTICAL,
                Duplex::FlipShortEdge => DMDUP_HORIZONTAL,
            };
            self.fields |= DM_DUPLEX;
        }
        if let Some(paper) = seed.paper {
            self.paper = paper_number(paper);
            self.fields |= DM_PAPERSIZE;
        }
    }

    /// The resolution this `DEVMODE` states in dots per inch, `(x, y)`: `dmPrintQuality` where it
    /// is positive, which `wingdi.h` makes the horizontal resolution, and `dmYResolution` beside it
    /// where stated, else the same. `None` where the quality is a device-independent `DMRES_*`
    /// level, which names no number of dots.
    #[must_use]
    pub fn resolution(&self) -> Option<(u32, u32)> {
        if !self.states(DM_PRINTQUALITY) {
            return None;
        }
        let x = u32::try_from(self.print_quality).ok().filter(|x| *x > 0)?;
        let y = if self.states(DM_YRESOLUTION) {
            u32::try_from(self.y_resolution)
                .ok()
                .filter(|y| *y > 0)
                .unwrap_or(x)
        } else {
            x
        };
        Some((x, y))
    }
}

/// `dmPaperSize`'s number as a [`PaperSize`].
#[must_use]
pub fn paper_size(number: i16) -> PaperSize {
    match number {
        DMPAPER_LETTER => PaperSize::Named(Paper::Letter),
        DMPAPER_TABLOID => PaperSize::Named(Paper::Tabloid),
        DMPAPER_LEGAL => PaperSize::Named(Paper::Legal),
        DMPAPER_A3 => PaperSize::Named(Paper::A3),
        DMPAPER_A4 => PaperSize::Named(Paper::A4),
        DMPAPER_A5 => PaperSize::Named(Paper::A5),
        other => PaperSize::Other(other),
    }
}

/// A named paper's `DMPAPER_*` number.
#[must_use]
pub fn paper_number(paper: Paper) -> i16 {
    match paper {
        Paper::Letter => DMPAPER_LETTER,
        Paper::Tabloid => DMPAPER_TABLOID,
        Paper::Legal => DMPAPER_LEGAL,
        Paper::A3 => DMPAPER_A3,
        Paper::A4 => DMPAPER_A4,
        Paper::A5 => DMPAPER_A5,
    }
}

/// The resolution a fallback region is drawn at when the reader gave no `--dpi` (ADR 4545): the
/// one the `DEVMODE` states, else the finest `DeviceCapabilities`' `DC_ENUMRESOLUTIONS` lists, the
/// larger of its two axes so that neither is drawn coarser than the device prints it, held inside
/// [`DPI_RANGE`]; `None` where the printer states neither.
#[must_use]
pub fn fallback_dpi(stated: Option<(u32, u32)>, listed: &[(i32, i32)]) -> Option<f32> {
    let finest = stated.map(|(x, y)| x.max(y)).or_else(|| {
        listed
            .iter()
            .filter_map(|&(x, y)| u32::try_from(x.max(y)).ok())
            .filter(|dpi| *dpi > 0)
            .max()
    })?;
    // Every resolution a driver states is far below 2^24, so the conversion is exact; a larger
    // number is clamped to the range's top either way.
    #[expect(
        clippy::cast_precision_loss,
        reason = "a printer's dots per inch is far below 2^24, where f32 holds every integer"
    )]
    let dpi = finest as f32;
    Some(dpi.clamp(*DPI_RANGE.start(), *DPI_RANGE.end()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_dialogs_devmode_states_only_what_its_fields_name() {
        let answered = Devmode {
            fields: DM_COPIES | DM_COLLATE | DM_DUPLEX | DM_PAPERSIZE,
            paper: DMPAPER_A4,
            copies: 3,
            collate: 1,
            duplex: DMDUP_HORIZONTAL,
            ..Devmode::default()
        };
        assert_eq!(
            answered.settings(),
            Settings {
                copies: Some(3),
                collate: Some(true),
                duplex: Some(Duplex::FlipShortEdge),
                paper: Some(PaperSize::Named(Paper::A4)),
            }
        );
        let silent = Devmode {
            fields: 0,
            ..answered
        };
        assert_eq!(silent.settings(), Settings::default());
        let other = Devmode {
            fields: DM_PAPERSIZE | DM_DUPLEX | DM_COPIES,
            paper: 13,
            duplex: 7,
            copies: 0,
            ..Devmode::default()
        };
        assert_eq!(
            other.settings(),
            Settings {
                paper: Some(PaperSize::Other(13)),
                ..Settings::default()
            }
        );
    }

    #[test]
    fn a_seed_is_what_the_dialog_reads_back() {
        let mut queue = Devmode {
            fields: DM_PAPERSIZE,
            paper: DMPAPER_LETTER,
            ..Devmode::default()
        };
        queue.seed(&Seed {
            copies: Some(2),
            collate: Some(false),
            duplex: Some(Duplex::FlipLongEdge),
            paper: Some(Paper::A3),
        });
        assert_eq!(
            queue.settings(),
            Settings {
                copies: Some(2),
                collate: Some(false),
                duplex: Some(Duplex::FlipLongEdge),
                paper: Some(PaperSize::Named(Paper::A3)),
            }
        );
        let mut untouched = Devmode::default();
        untouched.seed(&Seed::default());
        assert_eq!(untouched, Devmode::default());
        let mut many = Devmode::default();
        many.seed(&Seed {
            copies: Some(100_000),
            ..Seed::default()
        });
        assert_eq!(many.copies, i16::MAX);
    }

    #[test]
    fn every_named_paper_goes_out_and_comes_back_as_itself() {
        for paper in [
            Paper::A3,
            Paper::A4,
            Paper::A5,
            Paper::Letter,
            Paper::Legal,
            Paper::Tabloid,
        ] {
            assert_eq!(paper_size(paper_number(paper)), PaperSize::Named(paper));
        }
    }

    #[test]
    fn the_printers_resolution_is_its_stated_dots_else_its_finest_listed_inside_the_range() {
        let stated = Devmode {
            fields: DM_PRINTQUALITY | DM_YRESOLUTION,
            print_quality: 300,
            y_resolution: 600,
            ..Devmode::default()
        };
        assert_eq!(stated.resolution(), Some((300, 600)));
        assert_eq!(fallback_dpi(stated.resolution(), &[]), Some(600.0));
        let draft = Devmode {
            fields: DM_PRINTQUALITY,
            print_quality: -1,
            ..Devmode::default()
        };
        assert_eq!(draft.resolution(), None);
        assert_eq!(
            fallback_dpi(draft.resolution(), &[(300, 300), (600, 1200)]),
            Some(600.0)
        );
        assert_eq!(fallback_dpi(Some((72, 72)), &[]), Some(150.0));
        assert_eq!(fallback_dpi(None, &[(400, 400)]), Some(400.0));
        assert_eq!(fallback_dpi(None, &[]), None);
        let x_only = Devmode {
            fields: DM_PRINTQUALITY,
            print_quality: 360,
            ..Devmode::default()
        };
        assert_eq!(x_only.resolution(), Some((360, 360)));
    }

    /// The numbers above are `wingdi.h`'s; on Windows they are checked against Microsoft's own
    /// bindings, which `cargo check --all-targets` for a Windows target compiles.
    #[cfg(windows)]
    #[test]
    fn the_numbers_are_wingdis() {
        use windows::Win32::Graphics::Gdi as gdi;
        assert_eq!(DM_PAPERSIZE, gdi::DM_PAPERSIZE.0);
        assert_eq!(DM_COPIES, gdi::DM_COPIES.0);
        assert_eq!(DM_PRINTQUALITY, gdi::DM_PRINTQUALITY.0);
        assert_eq!(DM_DUPLEX, gdi::DM_DUPLEX.0);
        assert_eq!(DM_YRESOLUTION, gdi::DM_YRESOLUTION.0);
        assert_eq!(DM_COLLATE, gdi::DM_COLLATE.0);
        assert_eq!(DMDUP_SIMPLEX, gdi::DMDUP_SIMPLEX.0);
        assert_eq!(DMDUP_VERTICAL, gdi::DMDUP_VERTICAL.0);
        assert_eq!(DMDUP_HORIZONTAL, gdi::DMDUP_HORIZONTAL.0);
        assert_eq!(
            DMPAPER_LETTER,
            i16::try_from(gdi::DMPAPER_LETTER).unwrap_or(0)
        );
        assert_eq!(
            DMPAPER_TABLOID,
            i16::try_from(gdi::DMPAPER_TABLOID).unwrap_or(0)
        );
        assert_eq!(
            DMPAPER_LEGAL,
            i16::try_from(gdi::DMPAPER_LEGAL).unwrap_or(0)
        );
        assert_eq!(DMPAPER_A3, i16::try_from(gdi::DMPAPER_A3).unwrap_or(0));
        assert_eq!(DMPAPER_A4, i16::try_from(gdi::DMPAPER_A4).unwrap_or(0));
        assert_eq!(DMPAPER_A5, i16::try_from(gdi::DMPAPER_A5).unwrap_or(0));
    }
}
