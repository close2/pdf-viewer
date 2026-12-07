//! The package's `PrintTicket`, from ISO 32000-2 Table 147's print entries.
//!
//! ECMA-388 section 9.1.9 leaves the format of a `PrintTicket` part implementation-defined, and
//! a job-wide ticket is attached to the `FixedDocumentSequence` part (section 9.1.9.1). The format
//! written is Microsoft's Print Schema, the one the Print Document Package API reads
//! (<https://learn.microsoft.com/en-us/windows/win32/printdocs/printschema>), with two of its
//! keywords for Table 147's entries, `JobCopiesAllDocuments` and
//! `JobDuplexAllDocumentsContiguously`, and a third, `PageMediaSize`, for the paper a reader names
//! (RFC 0017 section 4.2's `--paper`), which no entry of Table 147 states; `--collate` is
//! `JobCollateAllDocuments` and `--tray` `JobInputBin` (ADR 4870). Table 147's other print entries
//! are not a printer's setting: `/PrintScaling` decides the placement the job makes
//! ([`crate::sheet`]), `/PickTrayByPDFSize` the paper each sheet asks for in its own page ticket
//! ([`MediaSize`]) under `JobInputBin`'s `AutoSelect`, and `/PrintPageRange` which pages the job
//! holds (ADR 4339 point 2, where they are a silent job's defaults).

use std::fmt::Write as _;

/// Table 147's `/Duplex`: "The paper handling option that shall be used when printing the PDF file
/// from the print dialogue."
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Duplex {
    /// `Simplex`: "Print single-sided".
    Simplex,
    /// `DuplexFlipShortEdge`: "Duplex and flip on the short edge of the sheet".
    FlipShortEdge,
    /// `DuplexFlipLongEdge`: "Duplex and flip on the long edge of the sheet".
    FlipLongEdge,
}

/// The settings a job carries to the printer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Ticket {
    /// Table 147's `/NumCopies`, or the reader's own count; `None` leaves the printer's default.
    pub copies: Option<u32>,
    /// Table 147's `/Duplex`; `None` leaves the printer's default.
    pub duplex: Option<Duplex>,
    /// The paper the reader named; `None` leaves the printer's default. No entry of Table 147
    /// states a paper, so only a reader's option sets it.
    pub paper: Option<Paper>,
    /// Whether the copies are collated, `psk:JobCollateAllDocuments`; `None` leaves the printer's
    /// default. No entry of Table 147 states a collation, so only a reader's option sets it.
    pub collate: Option<bool>,
    /// The input bin, `psk:JobInputBin`; `None` leaves the printer's default (ADR 4870).
    pub tray: Option<Tray>,
}

/// An input bin by the Print Schema's `JobInputBin` options, the five it names for every printer.
///
/// A printer's own bins ("Tray 2") are named only in its `PrintCapabilities`, in its own
/// namespace, which this tree does not read; these five are the ones a ticket can state without
/// it (ADR 4870).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tray {
    /// `psk:AutoSelect`: "Device will automatically choose best option based on configuration" —
    /// with each sheet's own `PageMediaSize`, the bin that holds the paper the sheet asks for,
    /// which is §12.2 Table 147's `/PickTrayByPDFSize`.
    Auto,
    /// `psk:Manual`: the default manual feed.
    Manual,
    /// `psk:Cassette`: a cassette.
    Cassette,
    /// `psk:Tractor`: a tractor feed.
    Tractor,
    /// `psk:AutoSheetFeeder`: an inkjet printer's sheet feeder.
    SheetFeeder,
}

impl Tray {
    /// The Print Schema option that names it.
    #[must_use]
    pub fn keyword(self) -> &'static str {
        match self {
            Self::Auto => "psk:AutoSelect",
            Self::Manual => "psk:Manual",
            Self::Cassette => "psk:Cassette",
            Self::Tractor => "psk:Tractor",
            Self::SheetFeeder => "psk:AutoSheetFeeder",
        }
    }
}

/// The paper one sheet asks for in its own page ticket, `psk:PageMediaSize` (ADR 4870): where a
/// job takes each page's paper from the page (§12.2 Table 147's `/PickTrayByPDFSize`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MediaSize {
    /// One of the six named sizes, portrait, which the sheet is.
    Named(Paper),
    /// `psk:CustomMediaSize`, width and height in microns as the sheet lays them out.
    Custom {
        /// `psk:PageMediaSizeMediaSizeWidth`, microns.
        width: u32,
        /// `psk:PageMediaSizeMediaSizeHeight`, microns.
        height: u32,
    },
}

impl MediaSize {
    /// The media of a sheet `width` by `height` points: the named size it is within half a point
    /// of, portrait, else that size in microns.
    #[must_use]
    pub fn of_sheet(width: f32, height: f32) -> Self {
        let named = Paper::ALL.into_iter().find(|paper| {
            let (w, h) = paper.points();
            (w - width).abs() <= 0.5 && (h - height).abs() <= 0.5
        });
        named.map_or_else(
            || Self::Custom {
                width: microns(width),
                height: microns(height),
            },
            Self::Named,
        )
    }
}

/// Points as whole microns: 25 400 microns to the inch, 72 points to the inch.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "clamped to u32's range and rounded first; a sheet is never near either end"
)]
fn microns(points: f32) -> u32 {
    (f64::from(points) * 25_400.0 / 72.0)
        .round()
        .clamp(0.0, f64::from(u32::MAX)) as u32
}

/// A paper by its Print Schema `PageMediaSize` keyword: the six sizes RFC 0017 section 4.2's `--paper`
/// takes by name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Paper {
    /// ISO 216 A3, `psk:ISOA3`.
    A3,
    /// ISO 216 A4, `psk:ISOA4`.
    A4,
    /// ISO 216 A5, `psk:ISOA5`.
    A5,
    /// North American Letter, `psk:NorthAmericaLetter`.
    Letter,
    /// North American Legal, `psk:NorthAmericaLegal`.
    Legal,
    /// North American Tabloid, `psk:NorthAmericaTabloid`.
    Tabloid,
}

impl Paper {
    /// The six, in `--paper`'s order.
    pub const ALL: [Self; 6] = [
        Self::A3,
        Self::A4,
        Self::A5,
        Self::Letter,
        Self::Legal,
        Self::Tabloid,
    ];

    /// Its width and height, portrait, in points (72 to the inch): ISO 216's A sizes in
    /// millimetres (A3 297 by 420, A4 210 by 297, A5 148 by 210) and ANSI's in inches (Letter 8.5
    /// by 11, Legal 8.5 by 14, Tabloid 11 by 17) — the sizes the Print Schema's keywords name by
    /// their `MediaSizeWidth` and `MediaSizeHeight` (`psk:ISOA4` is 210 000 by 297 000 microns).
    #[must_use]
    pub fn points(self) -> (f32, f32) {
        let millimetres = |w: f32, h: f32| (w * 72.0 / 25.4, h * 72.0 / 25.4);
        match self {
            Self::A3 => millimetres(297.0, 420.0),
            Self::A4 => millimetres(210.0, 297.0),
            Self::A5 => millimetres(148.0, 210.0),
            Self::Letter => (612.0, 792.0),
            Self::Legal => (612.0, 1008.0),
            Self::Tabloid => (792.0, 1224.0),
        }
    }

    /// The Print Schema keyword that names it.
    #[must_use]
    pub fn keyword(self) -> &'static str {
        match self {
            Self::A3 => "psk:ISOA3",
            Self::A4 => "psk:ISOA4",
            Self::A5 => "psk:ISOA5",
            Self::Letter => "psk:NorthAmericaLetter",
            Self::Legal => "psk:NorthAmericaLegal",
            Self::Tabloid => "psk:NorthAmericaTabloid",
        }
    }
}

const FRAMEWORK: &str =
    "http://schemas.microsoft.com/windows/2003/08/printing/printschemaframework";
const KEYWORDS: &str = "http://schemas.microsoft.com/windows/2003/08/printing/printschemakeywords";

/// A Print Schema `PrintTicket` document's opening, up to its first setting.
fn opening() -> String {
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\
         <psf:PrintTicket xmlns:psf=\"{FRAMEWORK}\" xmlns:psk=\"{KEYWORDS}\" \
         xmlns:xsi=\"http://www.w3.org/2001/XMLSchema-instance\" \
         xmlns:xsd=\"http://www.w3.org/2001/XMLSchema\" version=\"1\">"
    )
}

/// A `PrintTicket` that states no setting: the empty ticket section 17.1 attaches to a part for
/// which "no `PrintTicket` settings are specified" (\[S10.4]), whose content section 17.1.1 leaves
/// implementation-defined (ADR 4806). A Print Schema ticket with no feature and no parameter
/// changes nothing a consumer merges it over.
pub(crate) fn empty() -> String {
    let mut out = opening();
    out.push_str("</psf:PrintTicket>");
    out
}

/// A page's own `PrintTicket`: its paper, `media` (ADR 4870), and `profile`, a profile part of
/// the package, as ECMA-388 section
/// 15.1.7's output-ready profile: the clause lets a `PrintTicket` setting identify an ICC profile
/// "corresponding to a color space suitable for a particular device or device type".
///
/// The setting is the Print Schema's page-scoped pair, the `PageDeviceColorSpaceProfileURI`
/// parameter (a part name of this package) under the `PageDeviceColorSpaceUsage` feature's
/// `MatchToDefault`, whose consumer uses the profile as the device's colour space only where it
/// "determines that the profile ... can be used as a device color space profile" — section
/// 15.1.7's own condition, that the profile "is suitable for the output device conditions", left
/// where the clause leaves it (ADR 4705).
pub(crate) fn page(profile: Option<&str>, media: Option<MediaSize>) -> String {
    let mut out = opening();
    // Writing to a `String` cannot fail.
    if let Some(profile) = profile {
        let _ = write!(
            out,
            "<psf:Feature name=\"psk:PageDeviceColorSpaceUsage\">\
             <psf:Option name=\"psk:MatchToDefault\"/></psf:Feature>\
             <psf:ParameterInit name=\"psk:PageDeviceColorSpaceProfileURI\">\
             <psf:Value xsi:type=\"xsd:string\">{profile}</psf:Value></psf:ParameterInit>"
        );
    }
    match media {
        Some(MediaSize::Named(paper)) => {
            let _ = write!(
                out,
                "<psf:Feature name=\"psk:PageMediaSize\"><psf:Option name=\"{}\"/></psf:Feature>",
                paper.keyword()
            );
        }
        // The option's scored properties refer to its two parameters, and each parameter is set
        // by a `ParameterInit` of its own, the form `JobCopiesAllDocuments` is set by.
        Some(MediaSize::Custom { width, height }) => {
            let _ = write!(
                out,
                "<psf:Feature name=\"psk:PageMediaSize\"><psf:Option name=\"psk:CustomMediaSize\">\
                 <psf:ScoredProperty name=\"psk:MediaSizeWidth\">\
                 <psf:ParameterRef name=\"psk:PageMediaSizeMediaSizeWidth\"/></psf:ScoredProperty>\
                 <psf:ScoredProperty name=\"psk:MediaSizeHeight\">\
                 <psf:ParameterRef name=\"psk:PageMediaSizeMediaSizeHeight\"/></psf:ScoredProperty>\
                 </psf:Option></psf:Feature>\
                 <psf:ParameterInit name=\"psk:PageMediaSizeMediaSizeWidth\">\
                 <psf:Value xsi:type=\"xsd:integer\">{width}</psf:Value></psf:ParameterInit>\
                 <psf:ParameterInit name=\"psk:PageMediaSizeMediaSizeHeight\">\
                 <psf:Value xsi:type=\"xsd:integer\">{height}</psf:Value></psf:ParameterInit>"
            );
        }
        None => {}
    }
    out.push_str("</psf:PrintTicket>");
    out
}

impl Ticket {
    /// The ticket as a Print Schema `PrintTicket` document.
    #[must_use]
    pub fn markup(&self) -> String {
        let mut out = opening();
        if let Some(copies) = self.copies {
            // Writing to a `String` cannot fail.
            let _ = write!(
                out,
                "<psf:ParameterInit name=\"psk:JobCopiesAllDocuments\">\
                 <psf:Value xsi:type=\"xsd:integer\">{copies}</psf:Value></psf:ParameterInit>"
            );
        }
        if let Some(duplex) = self.duplex {
            let option = match duplex {
                Duplex::Simplex => "psk:OneSided",
                Duplex::FlipShortEdge => "psk:TwoSidedShortEdge",
                Duplex::FlipLongEdge => "psk:TwoSidedLongEdge",
            };
            let _ = write!(
                out,
                "<psf:Feature name=\"psk:JobDuplexAllDocumentsContiguously\">\
                 <psf:Option name=\"{option}\"/></psf:Feature>"
            );
        }
        if let Some(paper) = self.paper {
            let _ = write!(
                out,
                "<psf:Feature name=\"psk:PageMediaSize\"><psf:Option name=\"{}\"/></psf:Feature>",
                paper.keyword()
            );
        }
        if let Some(collate) = self.collate {
            let option = if collate {
                "psk:Collated"
            } else {
                "psk:Uncollated"
            };
            let _ = write!(
                out,
                "<psf:Feature name=\"psk:JobCollateAllDocuments\">\
                 <psf:Option name=\"{option}\"/></psf:Feature>"
            );
        }
        if let Some(tray) = self.tray {
            let _ = write!(
                out,
                "<psf:Feature name=\"psk:JobInputBin\"><psf:Option name=\"{}\"/></psf:Feature>",
                tray.keyword()
            );
        }
        out.push_str("</psf:PrintTicket>");
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn table_147s_entries_become_print_schema_keywords() {
        let ticket = Ticket {
            copies: Some(3),
            duplex: Some(Duplex::FlipLongEdge),
            paper: Some(Paper::A4),
            collate: None,
            tray: None,
        }
        .markup();
        assert!(ticket.contains("psk:ISOA4"), "{ticket}");
        assert!(ticket.contains(">3</psf:Value>"), "{ticket}");
        assert!(ticket.contains("psk:TwoSidedLongEdge"), "{ticket}");
        let silent = Ticket::default().markup();
        let collated = Ticket {
            collate: Some(true),
            tray: Some(Tray::Auto),
            ..Ticket::default()
        }
        .markup();
        assert!(
            collated.contains(
                "<psf:Feature name=\"psk:JobCollateAllDocuments\"><psf:Option name=\"psk:Collated\"/>"
            ),
            "{collated}"
        );
        assert!(
            collated.contains(
                "<psf:Feature name=\"psk:JobInputBin\"><psf:Option name=\"psk:AutoSelect\"/>"
            ),
            "{collated}"
        );
        assert!(!silent.contains("psf:Feature"), "{silent}");
    }

    /// ECMA-388 section 15.1.7's output-ready profile, named by its part.
    #[test]
    fn a_page_ticket_names_its_device_profile_under_match_to_default() {
        let ticket = page(Some("/Documents/1/Metadata/0.icc"), None);
        assert!(
            ticket.contains(
                "<psf:Feature name=\"psk:PageDeviceColorSpaceUsage\">\
                 <psf:Option name=\"psk:MatchToDefault\"/></psf:Feature>"
            ),
            "{ticket}"
        );
        assert!(
            ticket.contains(">/Documents/1/Metadata/0.icc</psf:Value>"),
            "{ticket}"
        );
    }
}
