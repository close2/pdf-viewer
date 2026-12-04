//! Which of RFC 0017 §3.5's rows a display-list construct is, and so whether the writer states it
//! in XPS markup or hands it to a fallback region.
//!
//! The table has three kinds: *exact*, *constructed* and *fallback*. This crate writes the exact
//! rows: fills under both rules, clips, strokes with their width, caps, joins and dashes, solid
//! colour, decoded images, constant alpha, isolated `Normal` groups and alpha soft masks without
//! a transfer function (ADRs 4423, 4425, 4426). Every other row — a constructed one not yet built
//! included — is named here as a [`Construct`] and drawn as the oracle's region (ADR 4427), so a
//! construct the writer cannot state is never written as something else.

use pdf_render::{
    BlendMode, Command, DisplayList, Image, ImageSource, LineJoin, Paint, SoftMaskKind, Stroke,
    TargetSpec,
};

use super::markup;

/// ECMA-388 section 18.2's Table 18–1: "Nested \<Canvas> elements", 16.
pub const DEEPEST_CANVAS: usize = 16;

/// A construct the writer does not state in markup, by the name of its row in RFC 0017 §3.5.
///
/// Each is the reason a fallback region exists, so it is what the job's report says beside the
/// region (ADR 4427 point 2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Construct {
    /// A shading as a fill's paint (§8.7.4.5): gradient brushes are ADR 4424's, not yet written.
    Shading,
    /// A blend mode other than `Normal` (§11.3.5): ECMA-388 section 18.5 composes by the
    /// painter's model alone.
    BlendMode,
    /// The list's overprint mode (§11.7.4), which reads the backdrop.
    Overprint,
    /// A knockout group (§11.4.6).
    Knockout,
    /// A clipped group whose alpha is shape (§11.6.4.3's alpha source flag): the oracle takes the
    /// clip into the group as shape, and ECMA-388 has no way to say so (ADR 4450).
    AlphaIsShapeClipped,
    /// A non-isolated group (§11.4.5); ADR 4425 point 2's construction is not yet written.
    NonIsolatedGroup,
    /// A group or page with its own blending colour space (§11.3.4, §11.6.6).
    BlendingSpace,
    /// A luminosity soft mask, or any soft mask with a transfer function (§11.6.5.1); ADR 4425
    /// point 3's construction is not yet written.
    MaskNotAlpha,
    /// A stroke of zero width or thinner than a device pixel (§8.4.3.2); ADR 4423 point 3's
    /// construction is not yet written.
    ThinnestLine,
    /// Mitre joins some of which §8.4.3.5's limit bevels and some it keeps; ADR 4423 point 2's
    /// filled outline is not yet written.
    MitreLimit,
    /// Automatic stroke adjustment (§10.7.5), which ECMA-388 states nothing like.
    StrokeAdjustment,
    /// A dash array §8.4.3.6 draws no dash of: negative, or summing to zero.
    DegenerateDashes,
    /// An image the oracle draws unsmoothed (§8.9.5.3's `/Interpolate false`, magnified); ADR
    /// 4426 point 3's enlargement is not yet written.
    UnsmoothedImage,
    /// An image whose samples are produced at the device's resolution (§11.6.5.2).
    DeviceGridImage,
    /// Coordinates past ECMA-388 section 18.2's ±10¹², not finite, or a geometry past its
    /// 100 000 points.
    PastTheLimits,
    /// Canvases nested past ECMA-388 section 18.2's 16.
    NestedTooDeep,
    /// A page whose transfer functions (§10.5) the oracle applies after compositing.
    TransferFunction,
    /// A page separated into spot plates or converted for a press (§8.6.6.4, §14.11.5).
    Separation,
    /// A list construct this writer does not know.
    Unknown,
}

impl Construct {
    /// The row's name and clause, as the report states it.
    #[must_use]
    pub fn row(self) -> &'static str {
        match self {
            Self::Shading => "shading (ISO 32000-2 §8.7.4.5)",
            Self::BlendMode => "blend mode other than Normal (§11.3.5)",
            Self::Overprint => "overprint (§11.7.4)",
            Self::Knockout => "knockout group (§11.4.6)",
            Self::AlphaIsShapeClipped => "clipped group whose alpha is shape (§11.6.4.3)",
            Self::NonIsolatedGroup => "non-isolated group (§11.4.5)",
            Self::BlendingSpace => "blending colour space (§11.3.4)",
            Self::MaskNotAlpha => "luminosity soft mask or mask with /TR (§11.6.5.1)",
            Self::ThinnestLine => "zero-width line (§8.4.3.2)",
            Self::MitreLimit => "miter limit (§8.4.3.5)",
            Self::StrokeAdjustment => "stroke adjustment (§10.7.5)",
            Self::DegenerateDashes => "dash array drawing no dash (§8.4.3.6)",
            Self::UnsmoothedImage => "image, /Interpolate false, magnified (§8.9.5.3)",
            Self::DeviceGridImage => "image on the device's grid (§11.6.5.2)",
            Self::PastTheLimits => "past ECMA-388 section 18.2's coordinate or point limits",
            Self::NestedTooDeep => "clip or group nesting past ECMA-388 section 18.2's 16",
            Self::TransferFunction => "transfer functions (§10.5)",
            Self::Separation => "spot plates or press conversion (§8.6.6.4, §14.11.5)",
            Self::Unknown => "a display-list construct this writer does not know",
        }
    }
}

/// Why a whole page is a fallback before any of its commands is asked: a state of the list
/// that the oracle applies to everything it composites.
pub(crate) fn page_state(list: &DisplayList) -> Option<Construct> {
    if list.transfers().is_some() {
        return Some(Construct::TransferFunction);
    }
    if list.blending().is_some() || list.grey_curve().is_some() || list.colour_cube().is_some() {
        return Some(Construct::BlendingSpace);
    }
    if list.separation().is_some() || list.press_conversion().is_some() {
        return Some(Construct::Separation);
    }
    if list.overprints() {
        return Some(Construct::Overprint);
    }
    None
}

/// What the classification needs besides the command.
pub(crate) struct Context<'a> {
    pub(crate) list: &'a DisplayList,
    pub(crate) target: TargetSpec,
}

impl Context<'_> {
    /// The first construct in `command` (its elements and its soft mask's commands included) that
    /// the writer does not state, or `None` where every part of it is an exact row.
    ///
    /// `depth` is the number of canvases already open around it.
    pub(crate) fn fallback(&self, command: &Command, depth: usize) -> Option<Construct> {
        let clips = self.clip_depth(command.clip());
        let mut own = depth.saturating_add(clips);
        if let Some(mask) = command.mask() {
            let Some(mask) = self.list.soft_mask(mask) else {
                return Some(Construct::Unknown);
            };
            if mask.kind != SoftMaskKind::Alpha
                || mask.transfer.is_some()
                || mask.luminance.is_some()
                || mask.black.is_some()
            {
                return Some(Construct::MaskNotAlpha);
            }
            // The mask's canvas, and the visual's canvas inside its brush.
            own = own.saturating_add(1);
            let inside = own.saturating_add(1);
            if let Some(found) = mask.commands.iter().find_map(|c| self.fallback(c, inside)) {
                return Some(found);
            }
        }
        if own > DEEPEST_CANVAS {
            return Some(Construct::NestedTooDeep);
        }
        match command.blend() {
            BlendMode::Normal => {}
            BlendMode::Overprint(_) => return Some(Construct::Overprint),
            _ => return Some(Construct::BlendMode),
        }
        match command {
            Command::Fill {
                path,
                transform,
                paint,
                ..
            } => Self::geometry(path, *transform).or_else(|| solid(paint)),
            Command::Stroke {
                path,
                transform,
                stroke,
                paint,
                ..
            } => Self::geometry(path, *transform)
                .or_else(|| solid(paint))
                .or_else(|| self.stroke(path, *transform, stroke)),
            Command::Image {
                image,
                transform,
                alpha,
                ..
            } => self.image(image, *transform, *alpha),
            Command::Group {
                commands,
                alpha,
                isolated,
                knockout,
                alpha_is_shape,
                blending,
                clip,
                ..
            } => {
                if *knockout {
                    return Some(Construct::Knockout);
                }
                if *alpha_is_shape && clip.is_some() {
                    return Some(Construct::AlphaIsShapeClipped);
                }
                if blending.is_some() {
                    return Some(Construct::BlendingSpace);
                }
                if !*isolated {
                    return Some(Construct::NonIsolatedGroup);
                }
                if !markup::representable(*alpha) {
                    return Some(Construct::PastTheLimits);
                }
                let inside = own.saturating_add(1);
                if inside > DEEPEST_CANVAS {
                    return Some(Construct::NestedTooDeep);
                }
                commands.iter().find_map(|c| self.fallback(c, inside))
            }
            // Outside a knockout group a backend may draw the object alone (the variant's own
            // guarantee), and a knockout group is a fallback before its elements are asked.
            Command::Shaped { object, .. } => self.fallback(object, depth),
            _ => Some(Construct::Unknown),
        }
    }

    /// How many clip canvases the command's clip chain opens.
    fn clip_depth(&self, clip: Option<pdf_render::ClipId>) -> usize {
        let mut depth = 0_usize;
        let mut at = clip;
        while let Some(id) = at {
            depth = depth.saturating_add(1);
            at = self.list.clip(id).and_then(|clip| clip.parent);
            if depth > DEEPEST_CANVAS {
                break;
            }
        }
        depth
    }

    /// Whether a path and its transform stay within section 18.2's limits.
    fn geometry(path: &pdf_render::Path, transform: pdf_render::Transform) -> Option<Construct> {
        let pdf_render::Transform { a, b, c, d, e, f } = transform;
        let fits = [a, b, c, d, e, f].into_iter().all(markup::representable)
            && markup::path_representable(path)
            && markup::point_count(path) <= markup::MOST_POINTS;
        (!fits).then_some(Construct::PastTheLimits)
    }

    /// ADR 4423's three strokes that are not pens: the thinnest line, the mixed mitre and §10.7.5.
    fn stroke(
        &self,
        path: &pdf_render::Path,
        transform: pdf_render::Transform,
        stroke: &Stroke,
    ) -> Option<Construct> {
        let to_device = transform.then(self.target.transform);
        if stroke.width <= 0.0 || stroke.is_thinnest_line(to_device) {
            return Some(Construct::ThinnestLine);
        }
        if stroke.adjust {
            return Some(Construct::StrokeAdjustment);
        }
        if !markup::representable(stroke.width)
            || !markup::representable(stroke.miter_limit)
            || !markup::representable(stroke.dash_phase)
            || !stroke.dash_array.iter().all(|d| markup::representable(*d))
        {
            return Some(Construct::PastTheLimits);
        }
        if !stroke.dash_array.is_empty()
            && (stroke.dash_array.iter().any(|d| *d < 0.0)
                || stroke.dash_array.iter().sum::<f32>() <= 0.0)
        {
            return Some(Construct::DegenerateDashes);
        }
        (mitre(path, stroke) == Mitre::Mixed).then_some(Construct::MitreLimit)
    }

    fn image(
        &self,
        image: &ImageSource,
        transform: pdf_render::Transform,
        alpha: f32,
    ) -> Option<Construct> {
        let ImageSource::Decoded(image) = image else {
            return Some(Construct::DeviceGridImage);
        };
        let pdf_render::Transform { a, b, c, d, e, f } = transform;
        if ![a, b, c, d, e, f, alpha]
            .into_iter()
            .all(markup::representable)
            || !image.is_consistent()
        {
            return Some(Construct::PastTheLimits);
        }
        let read_back = Image {
            interpolate: true,
            ..image.clone()
        };
        let placement = transform.then(self.target.transform);
        // A consumer resamples as it likes (ECMA-388 states no filter), and the read-back draws
        // every image as smoothed; an image the oracle draws as flat samples is ADR 4426 point 3's
        // construction, not this row.
        (image.is_smoothed(placement) != read_back.is_smoothed(placement))
            .then_some(Construct::UnsmoothedImage)
    }
}

/// Only a solid colour is a brush this writer states (ECMA-388 section 13.2).
fn solid(paint: &Paint) -> Option<Construct> {
    match paint {
        Paint::Solid(color) => (![color.r, color.g, color.b, color.a]
            .into_iter()
            .all(f32::is_finite))
        .then_some(Construct::PastTheLimits),
        _ => Some(Construct::Shading),
    }
}

/// How §8.4.3.5's limit falls on a path's mitre joins.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Mitre {
    /// No join is a mitre past the limit: ECMA-388's `StrokeMiterLimit` at the PDF limit clips
    /// none of them, since each tip lies within the limit times half the thickness.
    Kept,
    /// Every mitre join is past the limit: §8.4.3.5 bevels each, which is `Bevel`.
    Bevelled,
    /// Some are kept and some bevelled: ECMA-388 section 18.6.7.3 would clip the second kind
    /// rather than bevel it (ADR 4423 point 2).
    Mixed,
}

pub(crate) fn mitre(path: &pdf_render::Path, stroke: &Stroke) -> Mitre {
    if stroke.join != LineJoin::Miter {
        return Mitre::Kept;
    }
    let every = Stroke {
        miter_limit: f32::MAX,
        ..stroke.clone()
    };
    let sharpest = pdf_render::sharpest_admitted_mitre(path, &every);
    let admitted = pdf_render::sharpest_admitted_mitre(path, stroke);
    match (sharpest, admitted) {
        (None, _) => Mitre::Kept,
        (Some(_), None) => Mitre::Bevelled,
        (Some(sharpest), Some(admitted)) if sharpest <= admitted => Mitre::Kept,
        _ => Mitre::Mixed,
    }
}
