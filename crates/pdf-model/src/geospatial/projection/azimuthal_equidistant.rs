//! Azimuthal Equidistant, EPSG method 1125, Guidance Note 7-2 section 3.6.3.3: the geodesic's
//! own distance and azimuth from the origin, laid out as polar coordinates.
//!
//! The section states the projection through the two geodesic problems and Karney's algorithms
//! for them, which [`super::geodesic`] evaluates:
//!
//! - `E = FE + s12 sin α12`
//! - `N = FN + s12 cos α12`
//!
//! where `s12` and `α12` are the length and the initial azimuth of the geodesic from the origin
//! to the point, and back by `α12 = atan2(E − FE, N − FN)` and `s12 = [(E − FE)² + (N − FN)²]^½`
//! through the direct problem.
//!
//! The forward map reaches every point, along its shortest geodesic; a geodesic stops being the
//! shortest where it first meets the circle of the origin's opposite latitude, at an arc of π on
//! the auxiliary sphere (Karney 2013, section 5), so a grid point further out along its azimuth is
//! one no point projects to, and its reverse is refused (ADR 3922).

use super::geodesic::Geodesic;
use super::{LatLon, Projection, Refusal};

/// How far past π the auxiliary arc of a reverse may lie before the grid point is beyond the cut:
/// the forward map's own longest arcs come back at π within a few units of rounding.
const ARC_ROUNDING: f64 = 1e-12;

impl Projection {
    /// Section 3.6.3.3's forward formulas, `delta` being λ − λO, less the false easting and
    /// northing.
    pub(super) fn azimuthal_equidistant_forward(&self, latitude: f64, delta: f64) -> (f64, f64) {
        let origin = Self::get(self.parameters.origin_latitude);
        let line = Geodesic::new(self.ellipsoid).inverse(origin, latitude, delta);
        let (sin, cos) = line.azimuth_1.sin_cos();
        (line.distance * sin, line.distance * cos)
    }

    /// Section 3.6.3.3's reverse formulas, `x` and `y` being the easting and northing less the
    /// false easting and northing; refused past the cut, where no point projects.
    pub(super) fn azimuthal_equidistant_reverse(&self, x: f64, y: f64) -> Result<LatLon, Refusal> {
        let p = &self.parameters;
        let origin = Self::get(p.origin_latitude);
        let azimuth = x.atan2(y);
        let distance = x.hypot(y);
        let end = Geodesic::new(self.ellipsoid).direct(origin, azimuth, distance);
        if end.arc > std::f64::consts::PI + ARC_ROUNDING {
            return Err(self.outside());
        }
        Ok(LatLon {
            latitude: end.latitude,
            longitude: end.longitude_difference + Self::get(p.origin_longitude),
        })
    }
}
