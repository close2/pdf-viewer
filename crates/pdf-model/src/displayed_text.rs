//! The work allowance on the text a host-side read decodes for a person to read: names, labels,
//! outline titles, field values shown (the owner's `doc/questions/A1743`, ADR 4455).
//!
//! **Why a bound here and not ADR 1809's stop.** ADR 1809 retired the operator count because time
//! is the person's to stop, and the stop it names is the confined worker killed when the person
//! asks. These reads run in the window's own process — an outline read at open, a choice field's
//! options asked on every frame — where no worker can be killed, so a resource bound is the only
//! bound there is (review 2498, R12). A file that names one mebibyte string from every one of a
//! hundred thousand entries asks for a hundred gibibytes of decoded text from a file of two
//! megabytes, because `Document::get` shares the string and the decoding does not.
//!
//! **The figure is 2^24 bytes per read** — the read of one field's `/Opt`, one field's `/V`, one
//! outline, one `/Threads` list. It is what [`crate::outline::Outline`]'s item bound of 2^16 admits
//! at a 256-byte title each, which is longer than any line an outline panel can show; it is
//! counted in the *stored* bytes of each text string, charged before the string is decoded, so a
//! refused string costs nothing. ADR 4455 argues it beside `pdf_syntax::walk::WALK_ENTRIES`.
//!
//! A read that runs out stops there, keeps what it read, and records one [`pdf_syntax::Cut`] of
//! the bound `model/displayed-text-bytes` on the document's channel (ADR 4393): what was not read
//! is said, never dropped in silence.

use pdf_syntax::{Allowance, Cut, Document, Site};

/// Stored bytes of text strings one host-side read decodes for display (ADR 4455).
pub const DISPLAYED_TEXT_BYTES: u64 = 1 << 24;

/// One read's decoded text, charged to one [`Allowance`] of [`DISPLAYED_TEXT_BYTES`].
pub(crate) struct DisplayedText {
    allowance: Allowance,
    cut: Option<Cut>,
}

impl DisplayedText {
    /// A fresh allowance for one read.
    pub(crate) const fn new() -> Self {
        Self {
            allowance: Allowance::new(&crate::repair::DISPLAYED_TEXT_BYTES, DISPLAYED_TEXT_BYTES),
            cut: None,
        }
    }

    /// `bytes` decoded as §7.9.2.2's text string, or `None` once the read has run out — the
    /// string that would pass the allowance and every string after it.
    pub(crate) fn decode(&mut self, bytes: &[u8], at: Site) -> Option<String> {
        self.admits(bytes.len(), at)
            .then(|| pdf_syntax::text_string(bytes))
    }

    /// Charges a text string of `bytes` stored bytes, which its caller decodes itself where it
    /// returns `true`; `false` once the read has run out, as [`Self::decode`]'s `None`.
    pub(crate) fn admits(&mut self, bytes: usize, at: Site) -> bool {
        if self.cut.is_some() {
            return false;
        }
        // not a repair: a length in memory always fits 64 bits; were it not to, the largest
        //   charge refuses it.
        let units = u64::try_from(bytes).unwrap_or(u64::MAX);
        match self.allowance.charge(units, at) {
            Ok(()) => true,
            Err(cut) => {
                self.cut = Some(cut);
                false
            }
        }
    }

    /// Whether the read has run out, so that its caller stops asking.
    pub(crate) const fn is_cut(&self) -> bool {
        self.cut.is_some()
    }

    /// Ends the read, recording its cut on `document`'s channel if it ran out.
    pub(crate) fn end(self, document: &Document) -> Option<Cut> {
        if let Some(cut) = self.cut {
            document.record_cut(cut);
        }
        self.cut
    }
}
