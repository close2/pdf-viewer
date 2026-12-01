//! ISO 32000-2 §13.2.4.2's form `XObject` clip, drawn by the page renderer in its screen
//! annotation's rectangle (ADR 4179).
//!
//! Table 285:
//!
//! > The F and D entries in the media play parameters dictionary (see "Table 290 -Entries in a
//! > media play parameters dictionary") apply to a form XObject just as they do to a QuickTime
//! > movie.
//!
//! `/D` and `/RC` are a clock, which the viewer keeps ([`super::Playing::active_seconds`]); what
//! decides a mark on the page is this module's: which form, under which of Table 291's fits, over
//! which of Table 294's backgrounds.

use std::sync::Arc;

use pdf_render::{Transform, geom::Point};
use pdf_syntax::Stream;

use super::{Background, Clip, Data, Fit};

/// A form `XObject` clip playing in its screen annotation's rectangle, as the view state holds it
/// and the page renderer draws it.
#[derive(Debug, Clone)]
pub struct FormInRect {
    /// Table 285's `/D`, the form.
    pub form: Arc<Stream>,
    /// Table 291's `/F`, as the judgement settled it: never [`Fit::Scroll`], which a rectangle on a
    /// page cannot honour.
    pub fit: Fit,
    /// Table 294's `/B` and `/O`, which "shall be used if the media object does not entirely cover
    /// the rectangle or if it has transparent sections" — painted under the form.
    pub background: Background,
}

impl PartialEq for FormInRect {
    /// The same form object and the same parameters: the stream is compared by identity, because
    /// it is the document's object, and a byte comparison would cost a view-state comparison the
    /// size of the form.
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.form, &other.form)
            && self.fit == other.fit
            && self.background == other.background
    }
}

impl FormInRect {
    /// What a viable clip draws, where its data is a form `XObject` and Table 294 plays it in the
    /// rectangle; `None` for every other clip, and for a form Table 294's hidden window plays,
    /// which draws nothing.
    #[must_use]
    pub fn of(clip: &Clip) -> Option<Self> {
        let Data::Form(form) = &clip.data else {
            return None;
        };
        Some(Self {
            form: Arc::clone(form),
            fit: clip.playing.fit,
            background: clip.background?,
        })
    }
}

/// The matrix that draws a form, whose `/BBox` under its `/Matrix` is `bbox` and `matrix`, in the
/// rectangle `rect` under Table 291's `fit`.
///
/// The form's extent is §12.5.5's *transformed appearance box*, the smallest upright rectangle
/// around `/BBox` under `/Matrix`, as an appearance is placed; then:
///
/// - `0`, "scaled while preserving the aspect ratio so that the media and play rectangles have the
///   greatest possible intersection while still displaying all media content": the smaller of the
///   two scales on both axes;
/// - `1`, "so that the play rectangle is entirely filled, and the amount of media content that
///   does not fit within the play rectangle shall be minimised": the larger;
/// - `2`, "scaled independently so that the media and play rectangles are the same": each axis its
///   own, which is §12.5.5's own placement;
/// - `3` and `4`, "shall not be scaled": a scale of one;
/// - `5`, "the player's default setting": this player's is `0`, as the windows' is (ADR 3553).
///
/// Where the form does not fill the rectangle or is cut by it, it stands at the rectangle's
/// top-left corner — SMIL's default registration, the choice the windows make (ADR 3553). The
/// caller clips to the rectangle, which `1`, `3` and `4` need.
#[must_use]
pub(crate) fn placement(bbox: [f32; 4], matrix: Transform, rect: [f32; 4], fit: Fit) -> Transform {
    let corners = [
        Point::new(bbox[0], bbox[1]),
        Point::new(bbox[2], bbox[1]),
        Point::new(bbox[2], bbox[3]),
        Point::new(bbox[0], bbox[3]),
    ]
    .map(|corner| matrix.apply(corner));
    let (mut low, mut high) = (corners[0], corners[0]);
    for corner in corners {
        low = Point::new(low.x.min(corner.x), low.y.min(corner.y));
        high = Point::new(high.x.max(corner.x), high.y.max(corner.y));
    }
    // A form of no extent on an axis has no scale onto the rectangle there; one keeps it placed
    // rather than divided into nothing, as §12.5.5's placement does.
    let span = |from: f32, to: f32, onto: f32| {
        let extent = to - from;
        if extent.abs() > 1e-9 {
            onto / extent
        } else {
            1.0
        }
    };
    let across = span(low.x, high.x, rect[2] - rect[0]);
    let up = span(low.y, high.y, rect[3] - rect[1]);
    let (sx, sy) = match fit {
        Fit::Meet | Fit::PlayersDefault => (across.min(up), across.min(up)),
        Fit::Slice => (across.max(up), across.max(up)),
        Fit::Fill => (across, up),
        Fit::Scroll | Fit::Hidden => (1.0, 1.0),
    };
    // Top-left to top-left: the form's left edge at the rectangle's, its top at the rectangle's.
    matrix
        .then(Transform::translate(-low.x, -high.y))
        .then(Transform::scale(sx, sy))
        .then(Transform::translate(rect[0], rect[3]))
}

#[cfg(test)]
mod tests {
    use pdf_render::{Transform, geom::Point};

    use super::{Fit, placement};

    /// The image of the form's corners `(0, 0)` and `(w, h)`.
    fn corners(fit: Fit) -> (Point, Point) {
        let at = placement(
            [0.0, 0.0, 20.0, 10.0],
            Transform::IDENTITY,
            [100.0, 100.0, 140.0, 140.0],
            fit,
        );
        (
            at.apply(Point::new(0.0, 0.0)),
            at.apply(Point::new(20.0, 10.0)),
        )
    }

    /// A 20 × 10 form in a 40 × 40 rectangle: meet scales by 2 (the width fills), slice by 4 (the
    /// height fills), fill by 2 and 4, and hidden by 1 — each standing at the top-left corner,
    /// (100, 140).
    #[test]
    fn each_fit_scales_as_table_291_states() {
        let (low, high) = corners(Fit::Meet);
        assert_eq!((low.x, high.y, high.x, low.y), (100.0, 140.0, 140.0, 120.0));
        assert_eq!(corners(Fit::PlayersDefault), corners(Fit::Meet));
        let (low, high) = corners(Fit::Slice);
        assert_eq!((low.x, high.y, high.x, low.y), (100.0, 140.0, 180.0, 100.0));
        let (low, high) = corners(Fit::Fill);
        assert_eq!((low.x, high.y, high.x, low.y), (100.0, 140.0, 140.0, 100.0));
        let (low, high) = corners(Fit::Hidden);
        assert_eq!((low.x, high.y, high.x, low.y), (100.0, 140.0, 120.0, 130.0));
    }
}
