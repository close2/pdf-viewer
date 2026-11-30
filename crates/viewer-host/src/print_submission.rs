//! A print spool handed to a printer over IPP, after the reader's level has let the print through.
//!
//! RFC 0009 section 2.7, adopted by the owner (`doc/questions/A254`, question 1): "a job to CUPS
//! over IPP from `viewer-host` using `ipp`'s blocking client on `ureq`", whose "job body is the
//! spool container" ([`crate::spool`]). The host spools and submits; nothing confined touches a
//! socket, and the renderer's system calls are unchanged.
//!
//! # Whose choice each half is
//!
//! - **Whether to print at all is the reader's**, at the level they set for §7.6.4.2's bit 3
//!   (`CLAUDE.md`, *A document's restrictions are the reader's to set*). `viewer_core` asks that
//!   level and answers with `Event::Printing`; [`PrintGrant`] can be had only from that event, so
//!   no job is submitted that the level did not let through, and no document can submit one.
//! - **Which printer is the host's**: a [`Printer`] is built from a URI the host supplies — the
//!   person's choice in its dialogue, or this machine's print system — and never from anything a
//!   document states.
//! - **Which colourants the spool carries is the printer's**: [`Printer::accepts`] asks it what
//!   it takes, and [`Accepts::press_cmyk`] is the one reading of the answer (ADR 3911). The same
//!   answer goes to [`Printer::submit`], which sends a printer that takes no PDF nothing and says
//!   so (ADR 4095).
//!
//! # What is not built here
//!
//! `ipps://` is refused by name rather than attempted: the submission is plain IPP to this
//! machine's print system or its local network, and a TLS submission would take the `ring`
//! exception principle 3 grants only for a transmission checked the way `crate::submit` checks
//! one. That is the cost, written down, and ADR 3911 has it.

use std::time::Duration;

use ipp::prelude::{IppClient, IppOperationBuilder, IppPayload, Uri};

/// How long one IPP exchange may take before the job is said to have failed.
///
/// A print system on this machine answers in milliseconds; a network printer waking from sleep
/// takes seconds. A minute is long enough for the second and short enough that a printer which
/// never answers is reported rather than waited for.
const EXCHANGE: Duration = Duration::from_secs(60);

/// What the core's grant of a print says a submission may do.
///
/// Only [`PrintGrant::of`] makes one, and only from `Event::Printing`: the event is the reader's
/// level having let §7.6.4.2's bit 3 through, so holding a grant is holding that answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PrintGrant {
    /// What Table 22's bit 12 leaves of the job.
    fidelity: viewer_core::Fidelity,
}

impl PrintGrant {
    /// The grant an event carries, if it is the grant of a print.
    #[must_use]
    pub fn of(event: &viewer_core::Event) -> Option<Self> {
        match event {
            viewer_core::Event::Printing { fidelity, .. } => Some(Self {
                fidelity: *fidelity,
            }),
            _ => None,
        }
    }

    /// The scale a spooled page is drawn at for a printer that reports `dpi`: the clamp bit 12
    /// imposes where the reader's level obeys it, which is `crate::printing::scale_at`.
    #[must_use]
    pub fn scale(self, dpi: Option<f32>) -> f32 {
        crate::printing::scale_at(self.fidelity, dpi)
    }
}

/// Why a submission failed, worded for the person who asked to print.
#[derive(Debug, thiserror::Error)]
pub enum SubmissionError {
    /// The URI is not one this program submits to.
    #[error(
        "{0:?} is not a printer this program can submit to: it takes an ipp:// or http:// address"
    )]
    Address(String),
    /// The printer could not be reached, or answered with something other than IPP.
    #[error("the printer did not take the job: {0}")]
    Exchange(String),
    /// The printer answered, and refused.
    #[error("the printer refused the job: {0}")]
    Refused(String),
    /// The printer's `document-format-supported` lacks `application/pdf`, so it is not sent the
    /// spool, which is a PDF whatever its colourants; the formats it named are kept (ADR 4095).
    #[error(
        "the printer takes no application/pdf, which is the only format this program sends; it \
         takes {0:?}"
    )]
    NoPdf(Vec<String>),
}

/// What a printer says it takes.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Accepts {
    /// RFC 8011 section 5.4.22's `document-format-supported`, each a MIME type as it answered.
    pub formats: Vec<String>,
    /// RFC 8011 section 5.4.24's `color-supported`, where it answered.
    pub colour: Option<bool>,
}

impl Accepts {
    /// Whether a spool in a press's colourants is the job this printer is sent.
    ///
    /// **Where it takes PDF and prints in colour.** A printer that takes `application/pdf` is a
    /// PDF processor, and §8.6.5.5's `ICCBased` space is the one PDF names for "these four numbers
    /// are this press's" — so the spool's CMYK is a statement it reads rather than a format it
    /// has to declare. IPP has no attribute that says more about a consumer's colour management
    /// than that, and none is invented here (ADR 3911). A printer that takes PDF and says it
    /// prints no colour is sent the page as the screen draws it, in RGB and still as a PDF; a
    /// printer that takes no PDF is sent nothing, because [`Printer::submit`] refuses it by name
    /// (ADR 4095).
    #[must_use]
    pub fn press_cmyk(&self) -> bool {
        self.colour != Some(false) && self.formats.iter().any(|format| format == PDF)
    }

    /// Whether the printer takes the spool container at all: the condition [`Printer::submit`]
    /// sends under.
    #[must_use]
    pub fn pdf(&self) -> bool {
        self.formats.iter().any(|format| format == PDF)
    }
}

/// The MIME type the spool container is.
const PDF: &str = "application/pdf";

/// A printer, named by the host.
#[derive(Debug, Clone)]
pub struct Printer {
    /// Its IPP address.
    uri: Uri,
}

impl Printer {
    /// The printer at `address`, an `ipp://` or `http://` URI such as CUPS's
    /// `ipp://localhost:631/printers/<name>`.
    ///
    /// # Errors
    ///
    /// [`SubmissionError::Address`] for anything else, `ipps://` included (the module comment says
    /// why).
    pub fn at(address: &str) -> Result<Self, SubmissionError> {
        let refused = || SubmissionError::Address(address.to_owned());
        let uri: Uri = address.parse().map_err(|_| refused())?;
        match uri.scheme_str() {
            Some("ipp" | "http") if uri.host().is_some() => Ok(Self { uri }),
            _ => Err(refused()),
        }
    }

    /// RFC 8011 section 4.2.5's Get-Printer-Attributes, for the two attributes [`Accepts`] reads.
    ///
    /// # Errors
    ///
    /// [`SubmissionError::Exchange`] where the printer cannot be reached, and
    /// [`SubmissionError::Refused`] where it answers with an error status.
    pub fn accepts(&self, _grant: PrintGrant) -> Result<Accepts, SubmissionError> {
        let operation = IppOperationBuilder::get_printer_attributes(self.uri.clone())
            .attributes(["document-format-supported", "color-supported"])
            .build()
            .map_err(|error| SubmissionError::Exchange(error.to_string()))?;
        let response = self
            .client()
            .send(operation)
            .map_err(|error| exchange(&error))?;
        let status = response.header().status_code();
        if !status.is_success() {
            return Err(SubmissionError::Refused(status.to_string()));
        }
        let mut accepts = Accepts::default();
        for group in response.attributes().groups() {
            for attribute in group.attributes() {
                match attribute.name().as_ref() {
                    "document-format-supported" => accepts
                        .formats
                        .extend(attribute.value().into_iter().map(ToString::to_string)),
                    "color-supported" => {
                        if let ipp::value::IppValue::Boolean(colour) = attribute.value() {
                            accepts.colour = Some(*colour);
                        }
                    }
                    _ => {}
                }
            }
        }
        Ok(accepts)
    }

    /// RFC 8011 section 4.2.1's Print-Job: the spool, as `application/pdf`, under `title`, to a
    /// printer whose answer `accepts` — [`Self::accepts`]'s — names `application/pdf` among its
    /// `document-format-supported`.
    ///
    /// The spool is RFC 0009 section 2.8's container, a PDF whatever its colourants, so a printer
    /// that takes no PDF is not sent it in RGB instead: it is sent nothing (ADR 4095).
    ///
    /// Returns the job's `job-id` where the printer states one.
    ///
    /// # Errors
    ///
    /// [`SubmissionError::NoPdf`] where `accepts` names no `application/pdf`, before anything is
    /// sent; [`SubmissionError::Exchange`] where the printer cannot be reached, and
    /// [`SubmissionError::Refused`] where it answers with an error status.
    pub fn submit(
        &self,
        _grant: PrintGrant,
        accepts: &Accepts,
        spool: Vec<u8>,
        title: &str,
    ) -> Result<Option<i32>, SubmissionError> {
        if !accepts.pdf() {
            return Err(SubmissionError::NoPdf(accepts.formats.clone()));
        }
        let payload = IppPayload::new(std::io::Cursor::new(spool));
        let operation = IppOperationBuilder::print_job(self.uri.clone(), payload)
            .job_title(title)
            .document_format(PDF)
            .build()
            .map_err(|error| SubmissionError::Exchange(error.to_string()))?;
        let response = self
            .client()
            .send(operation)
            .map_err(|error| exchange(&error))?;
        let status = response.header().status_code();
        if !status.is_success() {
            return Err(SubmissionError::Refused(status.to_string()));
        }
        Ok(response.attributes().groups().iter().find_map(|group| {
            match group.get("job-id").map(ipp::attribute::IppAttribute::value) {
                Some(ipp::value::IppValue::Integer(id)) => Some(*id),
                _ => None,
            }
        }))
    }

    /// The blocking client, built per exchange: a print is an operation after open, so nothing
    /// of IPP is constructed until the first job asks (RFC 0009 section 2.11).
    fn client(&self) -> IppClient {
        IppClient::builder(self.uri.clone())
            .request_timeout(EXCHANGE)
            .build()
    }
}

/// An exchange that failed below IPP, worded.
fn exchange(error: &ipp::error::IppError) -> SubmissionError {
    SubmissionError::Exchange(error.to_string())
}

#[cfg(test)]
mod tests;
