//! The package's `PrintTicket`, from ISO 32000-2 Table 147's print entries.
//!
//! ECMA-388 section 9.1.9 leaves the format of a `PrintTicket` part implementation-defined, and
//! a job-wide ticket is attached to the `FixedDocumentSequence` part (section 9.1.9.1). The format
//! written is Microsoft's Print Schema, the one the Print Document Package API reads
//! (<https://learn.microsoft.com/en-us/windows/win32/printdocs/printschema>), with two of its
//! keywords for Table 147's entries, `JobCopiesAllDocuments` and
//! `JobDuplexAllDocumentsContiguously`, and a third, `PageMediaSize`, for the paper a reader names
//! (RFC 0017 section 4.2's `--paper`), which no entry of Table 147 states. Table 147's other
//! print entries are not a printer's setting: `/PrintScaling` and `/PickTrayByPDFSize` decide the
//! placement the host makes, and `/PrintPageRange` which pages the job holds (ADR 4339 point 2,
//! where they are a silent job's defaults).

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

/// A page's `PrintTicket` naming `profile`, a profile part of the package, as ECMA-388 section
/// 15.1.7's output-ready profile: the clause lets a `PrintTicket` setting identify an ICC profile
/// "corresponding to a color space suitable for a particular device or device type".
///
/// The setting is the Print Schema's page-scoped pair, the `PageDeviceColorSpaceProfileURI`
/// parameter (a part name of this package) under the `PageDeviceColorSpaceUsage` feature's
/// `MatchToDefault`, whose consumer uses the profile as the device's colour space only where it
/// "determines that the profile ... can be used as a device color space profile" — section
/// 15.1.7's own condition, that the profile "is suitable for the output device conditions", left
/// where the clause leaves it (ADR 4705).
pub(crate) fn device_profile(profile: &str) -> String {
    let mut out = opening();
    // Writing to a `String` cannot fail.
    let _ = write!(
        out,
        "<psf:Feature name=\"psk:PageDeviceColorSpaceUsage\">\
         <psf:Option name=\"psk:MatchToDefault\"/></psf:Feature>\
         <psf:ParameterInit name=\"psk:PageDeviceColorSpaceProfileURI\">\
         <psf:Value xsi:type=\"xsd:string\">{profile}</psf:Value></psf:ParameterInit>\
         </psf:PrintTicket>"
    );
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
        }
        .markup();
        assert!(ticket.contains("psk:ISOA4"), "{ticket}");
        assert!(ticket.contains(">3</psf:Value>"), "{ticket}");
        assert!(ticket.contains("psk:TwoSidedLongEdge"), "{ticket}");
        let silent = Ticket::default().markup();
        assert!(!silent.contains("psf:Feature"), "{silent}");
    }

    /// ECMA-388 section 15.1.7's output-ready profile, named by its part.
    #[test]
    fn a_page_ticket_names_its_device_profile_under_match_to_default() {
        let ticket = device_profile("/Documents/1/Metadata/0.icc");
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
