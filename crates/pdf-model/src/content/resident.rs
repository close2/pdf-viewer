//! One resident account per confined interpretation: what a page keeps alive at once, line by
//! line, against one total taken from the worker that interprets it (ADR 4485; the project owner's
//! `doc/questions/A1745`).
//!
//! # Why one account
//!
//! A page is interpreted in a confined worker whose address space `pdf_sandbox` limits to
//! [`pdf_sandbox::INTERPRETER_ADDRESS_SPACE_LIMIT`]. That ceiling is one number, so what the page
//! holds is asked against one number: a bound per kind would divide the same four gibibytes once
//! per kind, and a page heavy in two kinds would fill both and be killed by the kernel rather than
//! refused by name (review 2498, R13). `CLAUDE.md` principle 3 asks for "\[e]xplicit memory and
//! time budgets" against "pathological content"; this is the memory one, and it is whole.
//!
//! # Its lines
//!
//! - **the display list** and its readback, as [`super::list_budget`] charges them, which keeps
//!   its own cap, [`super::MAX_LIST_BYTES`], as this line's;
//! - **the distinct rasters** the list draws, each charged once by the identity of the `Arc` its
//!   samples sit behind, however often the page draws it (A1715, ADR 4486);
//! - **the fonts' resident bytes**, as `pdf_font::LoadedFont::loaded_bytes` and
//!   `crate::type3::Type3Font::resident_bytes` report them, each distinct font once (A1719, ADR
//!   4487); a font's kept outlines are bounded per font and charged by the document's font cache;
//! - **the colour tables**: the presses a page names (ADR 2532) and the meshes its shadings hold
//!   (ADR 2546);
//! - **the state stacks**: what every graphics state a `q` saved holds beside itself — its dash
//!   array and its colour spaces' tables — while it is saved (ADR 4488).
//!
//! `pdf-font` and `pdf-colour` report their sizes and never hold the account (A1745): the crate
//! that interprets is the one that knows which of their objects one page keeps.
//!
//! # What the figures are
//!
//! An estimate of each allocation from the lengths that make it, never the allocator's own count,
//! so the refusal is a function of the document alone and the same on every machine — the
//! property [`super::list_budget`] states for its own line.

use std::collections::BTreeMap;
use std::sync::Arc;

use pdf_render::ImageSource;

use super::Interpreter;
use super::font::Font;
use super::report::Unsupported;

/// What the worker may hold beside the account's lines: one decode's raster before it is charged.
///
/// A raster is charged when its decode has made it (`Interpreter::charge_raster`), because only
/// then is there an `Arc` whose identity says whether the page already holds it. So the account
/// must leave room for the largest raster one decode makes before its charge is asked:
/// `image::MAX_SAMPLES` samples, 2²⁸, at four bytes a sample in the RGBA the list keeps, which is
/// one gibibyte. The decode writes that raster once, into the allocation the list keeps, rather
/// than beside it and then copied in (ADR 6349).
///
/// What a decode holds beside its raster is not in this figure, and ADR 6349 counts each: the
/// plane of the mask paired with it, at one byte a sample; a `DCTDecode` frame while it is copied
/// out of the buffer the sandbox's answer was read into; the combination's raster where a mask's
/// grid is finer than its image's; and the filter chain's output, which `pdf_syntax`'s stream
/// limit bounds.
pub const RESIDENT_HEADROOM: u64 = 1 << 30;

/// The account's total: the worker's ceiling less [`RESIDENT_HEADROOM`], three gibibytes.
///
/// A page whose lines together pass it is refused by name, as [`Unsupported::ResidentBytes`] and
/// a cut of `model/resident-bytes` on the document's channel, before the worker's ceiling ends the
/// worker in silence.
pub const RESIDENT_BYTES: u64 =
    pdf_sandbox::INTERPRETER_ADDRESS_SPACE_LIMIT.saturating_sub(RESIDENT_HEADROOM);

/// What one interpretation charged to each line of its resident account (ADR 4485).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ResidentLines {
    /// The display list and its readback.
    pub list: usize,
    /// The distinct rasters the list draws, each once.
    pub rasters: usize,
    /// The distinct fonts the page selected, at what their loads made.
    pub fonts: usize,
    /// The presses and the shading meshes.
    pub colour_tables: usize,
    /// What the saved graphics states hold beside themselves: the figure when the account was
    /// last asked, and in [`crate::Interpretation::resident`] the most it reached.
    pub state_stacks: usize,
}

impl ResidentLines {
    /// The lines together, in bytes.
    #[must_use]
    pub const fn total(self) -> u64 {
        // not a repair: a saturating sum of this reader's own figures.
        let sum = self
            .list
            .saturating_add(self.rasters)
            .saturating_add(self.fonts)
            .saturating_add(self.colour_tables)
            .saturating_add(self.state_stacks);
        sum as u64
    }
}

/// The lines the account keeps itself, beside the list's and the colour tables', which their own
/// owners count (ADR 4485).
#[derive(Debug, Clone, Default)]
pub(super) struct Resident {
    /// Each raster charged, by the address of its samples, holding the samples so that the address
    /// names this raster for as long as it is a key here — a freed one could be handed to the next.
    rasters: BTreeMap<usize, Arc<Vec<u8>>>,
    /// Their bytes.
    raster_bytes: usize,
    /// Each font charged, by the address of its loaded form, with what it was charged; held for
    /// the reason the rasters are.
    fonts: BTreeMap<usize, (Font, usize)>,
    /// Their bytes.
    font_bytes: usize,
    /// What the saved graphics states hold now.
    states: usize,
    /// The most they held.
    states_peak: usize,
    /// The share of the account the other pieces of a divided read hold, which this one may not
    /// spend (ADR 1880); zero for a run that is the whole page.
    held_back: u64,
}

impl Resident {
    /// Makes this the account of one of `pieces` pieces of a page's stream, which may spend its
    /// share of the total and no more, as `ListBudget::for_piece` gives each its share of the
    /// list's line (ADR 1880).
    pub(super) fn hold_back_for(&mut self, pieces: usize) {
        // not a repair: a count of this reader's own pieces, and an arithmetic guard on its budget.
        let pieces = u64::try_from(pieces).unwrap_or(u64::MAX);
        let share = RESIDENT_BYTES.checked_div(pieces).unwrap_or(RESIDENT_BYTES);
        self.held_back = RESIDENT_BYTES.saturating_sub(share);
    }

    /// Takes a later piece's charges into this one, each raster and font still once, and gives
    /// back the share it held for the others (ADR 1880).
    pub(super) fn absorb(&mut self, piece: Self) {
        for (address, samples) in piece.rasters {
            if let std::collections::btree_map::Entry::Vacant(entry) = self.rasters.entry(address) {
                self.raster_bytes = self.raster_bytes.saturating_add(samples.len());
                entry.insert(samples);
            }
        }
        for (address, (font, bytes)) in piece.fonts {
            if let std::collections::btree_map::Entry::Vacant(entry) = self.fonts.entry(address) {
                self.font_bytes = self.font_bytes.saturating_add(bytes);
                entry.insert((font, bytes));
            }
        }
        self.states_peak = self
            .states_peak
            .max(self.states.saturating_add(piece.states_peak));
        self.held_back = 0;
    }

    /// The figures this account keeps, as the lines of a report.
    pub(super) const fn own_lines(&self, list: usize, colour_tables: usize) -> ResidentLines {
        ResidentLines {
            list,
            rasters: self.raster_bytes,
            fonts: self.font_bytes,
            colour_tables,
            state_stacks: self.states,
        }
    }

    /// Whether `lines` and the share held back for other pieces pass [`RESIDENT_BYTES`].
    pub(super) const fn passes(&self, lines: ResidentLines) -> bool {
        lines.total().saturating_add(self.held_back) > RESIDENT_BYTES
    }

    /// The most the state stacks held.
    pub(super) const fn states_peak(&self) -> usize {
        self.states_peak
    }
}

impl super::GraphicsState {
    /// What a saved copy of this state holds, in bytes: the copy and the two text matrices saved
    /// beside it, its dash array, its colour spaces' tables as `pdf-colour` reports them, and the
    /// font's label (review 2491, Q09; ADR 4488). The rest it holds is shared through an `Arc` or
    /// an `Rc`, which a copy counts rather than copies.
    pub(super) fn saved_bytes(&self) -> usize {
        size_of::<(Self, pdf_render::Transform, pdf_render::Transform)>()
            .saturating_add(
                self.stroke
                    .dash_array
                    .len()
                    .saturating_mul(size_of::<f32>()),
            )
            .saturating_add(self.fill_space.resident_bytes())
            .saturating_add(self.stroke_space.resident_bytes())
            .saturating_add(self.text.font_name.len())
    }
}

/// The address an `Arc` shares, which names one allocation while the `Arc` is held.
fn address<T: ?Sized>(shared: &Arc<T>) -> usize {
    Arc::as_ptr(shared).cast::<u8>().addr()
}

impl Interpreter<'_> {
    /// Charges a raster the list is about to draw, once by its samples' identity, and says whether
    /// the account is then past its total — in which case the caller does not draw it (A1715, ADR
    /// 4486).
    ///
    /// A raster produced at the device's scale has no samples yet; what it costs is the
    /// backend's, at the device's resolution, and is not the interpretation's to hold.
    pub(super) fn charge_raster(&mut self, image: &ImageSource) -> bool {
        let ImageSource::Decoded(image) = image else {
            return false;
        };
        let key = address(&image.data);
        let resident = &mut self.resident;
        if resident.rasters.contains_key(&key) {
            return false;
        }
        resident.raster_bytes = resident.raster_bytes.saturating_add(image.data.len());
        resident.rasters.insert(key, Arc::clone(&image.data));
        self.list_past(0)
    }

    /// Charges a font the page selects, once by its identity, at what its load made, and says
    /// whether the account is then past its total (A1719, ADR 4487).
    ///
    /// **Its outlines are not charged here.** What a font keeps of them depends on which glyphs
    /// every interpretation through the same `FontCache` drew before this one, so charging them
    /// would make a page's refusal depend on the pages read before it — and `interpret` is a
    /// function of the document. They are bounded per font where they are kept,
    /// [`pdf_font::MAX_OUTLINE_BYTES`], and charged by the document's font cache.
    pub(super) fn charge_font(&mut self, font: &Font) -> bool {
        let key = match font {
            Font::Program(program) => address(program),
            Font::Type3(type3) => address(type3),
        };
        let resident = &mut self.resident;
        if resident.fonts.contains_key(&key) {
            return false;
        }
        let bytes = font.loaded_bytes();
        resident.font_bytes = resident.font_bytes.saturating_add(bytes);
        resident.fonts.insert(key, (font.clone(), bytes));
        self.list_past(0)
    }

    /// Charges a graphics state a `q` saves, by what it holds beside itself (ADR 4488). Asked
    /// against the total at the loop's next check, which is at most `CHECK_EVERY` operators on.
    pub(super) fn charge_saved_state(&mut self, bytes: usize) {
        let resident = &mut self.resident;
        resident.states = resident.states.saturating_add(bytes);
        resident.states_peak = resident.states_peak.max(resident.states);
    }

    /// Gives back what a saved graphics state held, when a `Q` restores it or its stream ends.
    pub(super) fn release_saved_state(&mut self, bytes: usize) {
        self.resident.states = self.resident.states.saturating_sub(bytes);
    }

    /// Notes the refusal of the account by name, and records its cut on the document's channel
    /// (`doc/questions/A1746`).
    pub(super) fn refuse_resident(&mut self, lines: ResidentLines) {
        let spent = lines.total().saturating_add(self.resident.held_back);
        self.document.record_cut(crate::repair::resident_cut(
            self.content_site(),
            spent,
            RESIDENT_BYTES,
        ));
        self.note(Unsupported::ResidentBytes {
            lines,
            total: RESIDENT_BYTES,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::{RESIDENT_BYTES, RESIDENT_HEADROOM, Resident, ResidentLines};

    #[test]
    fn the_total_is_the_worker_less_the_headroom() {
        assert_eq!(
            RESIDENT_BYTES.saturating_add(RESIDENT_HEADROOM),
            pdf_sandbox::INTERPRETER_ADDRESS_SPACE_LIMIT
        );
        assert!(
            RESIDENT_BYTES >= super::super::MAX_LIST_BYTES as u64,
            "the list's line fits inside the account"
        );
    }

    #[test]
    fn a_piece_spends_its_share_and_no_more() {
        let mut piece = Resident::default();
        piece.hold_back_for(4);
        let share = RESIDENT_BYTES / 4;
        let at = |bytes: u64| ResidentLines {
            rasters: usize::try_from(bytes).unwrap_or(usize::MAX),
            ..ResidentLines::default()
        };
        assert!(!piece.passes(at(share)), "its own share fits");
        assert!(piece.passes(at(share + 1)), "a byte past it does not");
    }
}
