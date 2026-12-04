//! The package's `PrintTicket`, from ISO 32000-2 Table 147's print entries.
//!
//! ECMA-388 section 9.1.9 leaves the format of a `PrintTicket` part implementation-defined, and
//! a job-wide ticket is attached to the `FixedDocumentSequence` part (section 9.1.9.1). The format
//! written is Microsoft's Print Schema, the one the Print Document Package API reads
//! (<https://learn.microsoft.com/en-us/windows/win32/printdocs/printschema>), with two of its
//! keywords: `JobCopiesAllDocuments` and `JobDuplexAllDocumentsContiguously`. Table 147's other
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
}

const FRAMEWORK: &str =
    "http://schemas.microsoft.com/windows/2003/08/printing/printschemaframework";
const KEYWORDS: &str = "http://schemas.microsoft.com/windows/2003/08/printing/printschemakeywords";

impl Ticket {
    /// The ticket as a Print Schema `PrintTicket` document.
    #[must_use]
    pub fn markup(&self) -> String {
        let mut out = format!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\
             <psf:PrintTicket xmlns:psf=\"{FRAMEWORK}\" xmlns:psk=\"{KEYWORDS}\" \
             xmlns:xsi=\"http://www.w3.org/2001/XMLSchema-instance\" \
             xmlns:xsd=\"http://www.w3.org/2001/XMLSchema\" version=\"1\">"
        );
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
        }
        .markup();
        assert!(ticket.contains(">3</psf:Value>"), "{ticket}");
        assert!(ticket.contains("psk:TwoSidedLongEdge"), "{ticket}");
        let silent = Ticket::default().markup();
        assert!(!silent.contains("psf:Feature"), "{silent}");
    }
}
