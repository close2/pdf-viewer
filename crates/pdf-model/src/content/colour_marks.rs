//! ADR 4618's side table of a print interpretation's own colours: which solid fills and strokes
//! were an `ICCBased` colour (ISO 32000-2 §8.6.5.5), or a `DeviceCMYK` one drawn through the output
//! intent's profile (§14.11.5), that the oracle converted and nothing else touched, with the
//! colour's components and the profile's bytes, so that a print job asked for the document's own
//! colours can send those values under that profile (ADRs 4619 and 4621).
//!
//! A mark is pushed only where nothing but the profile's own transform stands between the values
//! and the page (ADR 4618 point 2), because the spool states a colour and not the arithmetic the
//! oracle did after converting it: constant alpha, a blend mode, a soft mask, §10.5's transfer
//! functions and §8.6.7's overprint each act on the converted colour, a group's blending space
//! converts it a second time, and XPS states no rendering intent per element. Every `ICCBased`
//! solid colour left out is counted by why ([`pdf_render::ColoursInSrgb`]).

use std::sync::Arc;

use pdf_render::{BlendMode, Command, Paint};

use crate::colour::{ColourSpace, Compositing};
use crate::content::{GraphicsState, Interpreter};
use crate::icc::Rendering;
use crate::optional_content::Purpose;
use crate::transfer::Transfer;

impl Interpreter<'_> {
    /// [`Interpreter::draw_mark`] for a fill or stroke painted from `state`'s colour, noting the
    /// command's `ICCBased` colour first when the page is interpreted for print. A page drawn for
    /// the screen pays one comparison a mark for it.
    pub(super) fn draw_painted_mark(
        &mut self,
        command: Command,
        transfer: Option<Arc<Transfer>>,
        state: &GraphicsState,
    ) {
        if self.view.purpose() == Purpose::Print {
            self.note_colour_mark(&command, transfer.is_some(), state);
        }
        self.draw_mark(command, transfer);
    }

    /// ADR 4618 point 2's conditions over one command, in the order the reasons are counted.
    #[cold]
    fn note_colour_mark(&mut self, command: &Command, transferred: bool, state: &GraphicsState) {
        let (path, transform, paint, mask, blend, stroke) = match command {
            Command::Fill {
                path,
                transform,
                paint,
                mask,
                blend,
                ..
            } => (path, *transform, paint, *mask, *blend, false),
            Command::Stroke {
                path,
                transform,
                paint,
                mask,
                blend,
                ..
            } => (path, *transform, paint, *mask, *blend, true),
            _ => return,
        };
        let Paint::Solid(painted) = paint else {
            return;
        };
        // An uncoloured pattern's tint paints through the pattern's own binding, not the source.
        if state.pattern_tint.is_some() {
            return;
        }
        let source = if stroke {
            state.stroke_source.as_ref()
        } else {
            state.fill_source.as_ref()
        };
        // An `ICCBased` colour under its own profile (ADR 4619), and a `DeviceCMYK` one under the
        // CMYK profile of the output intent the oracle drew it through (§14.11.5, ADR 4621; which
        // intent that is, ADR 4665). A `DefaultCMYK` already made the selection `ICCBased`
        // (§8.6.5.6), and `DeviceCMYK` with no such intent is the oracle's §10.4.2.5 conversion,
        // which no profile states: neither marked nor counted.
        let intent = match &self.output_intent {
            Some(ColourSpace::Icc { profile }) if profile.channels() == 4 => Some(profile),
            _ => None,
        };
        let Some(((profile, values), output_intent)) = source.and_then(|source| {
            source
                .icc()
                .map(|icc| (icc, false))
                .or_else(|| intent.zip(source.device_cmyk()).map(|cmyk| (cmyk, true)))
        }) else {
            return;
        };
        let overprinting = if stroke {
            state.overprint_stroking
        } else {
            state.overprint_filling
        };
        let counts = &mut self.colours_in_srgb;
        let left_in_srgb = if painted.a < 1.0
            || mask.is_some()
            || blend != BlendMode::Normal
            || self.soft_mask_depth > 0
        {
            Some(&mut counts.transparency)
        } else if transferred {
            Some(&mut counts.transfer)
        } else if overprinting {
            Some(&mut counts.overprint)
        } else if state.rendering() != Rendering::compensating() {
            // The oracle's own default, Table 51's intent with §8.6.5.9's `Default` compensated,
            // is the one conversion check 3 can read back without the state that chose it.
            Some(&mut counts.intent)
        } else if !matches!(self.compositing, Compositing::Device) || self.cmyk_group.is_some() {
            Some(&mut counts.blending_space)
        } else if profile.source().is_none()
            || profile.ranges().any(|range| range != (0.0, 1.0))
            || values.iter().any(|value| !value.is_finite())
        {
            // ADR 4619 point 2: only the unit interval ECMA-388 section 15.2 clamps to.
            Some(&mut counts.profile)
        } else {
            None
        };
        if let Some(count) = left_in_srgb {
            *count = count.saturating_add(1);
            return;
        }
        let Some(bytes) = profile.source() else {
            return;
        };
        self.colour_marks.push(pdf_render::ColourMark {
            path: Arc::clone(path),
            transform,
            stroke,
            painted: *painted,
            // not a repair: §8.4.1 clips the current colour "into valid range", which ADR 4625 has
            // already found is the unit interval, and ECMA-388 section 15.2 clamps it the same way.
            components: values.iter().map(|value| value.clamp(0.0, 1.0)).collect(),
            profile: Arc::clone(bytes),
            output_intent,
        });
    }
}
