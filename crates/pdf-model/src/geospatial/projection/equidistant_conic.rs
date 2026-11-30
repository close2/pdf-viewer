//! Equidistant Conic, EPSG method 1119, Guidance Note 7-2 section 3.4.5: the ellipsoidal cone on
//! which the meridional arc between two parallels is the ellipsoid's, placed by a false origin.
//!
//! The section's `n = a (m1 – m2) / (M2 – M1)` states no cone where the two standard parallels
//! are one parallel (nought over nought) or lie either side of the equator at one distance from
//! it (`n = 0`, a cylinder); it prints no formula for either, and [`Projection::new`] refuses
//! both (ADR 4093).

use super::cassini::{footpoint_latitude, meridian_distance};
use super::{LatLon, Projection};

/// Section 3.4.5's constants of the projection: `n`, `G` and `rF`.
pub(super) struct Cone {
    /// `n = a (m1 – m2) / (M2 – M1)`.
    pub(super) n: f64,
    /// `G = (m1 / n) + (M1 / a)`.
    g: f64,
    /// `rF = a G – MF`.
    r_f: f64,
}

impl Projection {
    /// Section 3.4.5's `m = cos φ / (1 – e² sin² φ)^0.5`.
    fn equidistant_conic_m(&self, latitude: f64) -> f64 {
        let e2 = self.ellipsoid.eccentricity_squared();
        latitude.cos() / (1.0 - e2 * latitude.sin().powi(2)).sqrt()
    }

    /// Section 3.4.5's constants, from the two standard parallels and the false origin.
    pub(super) fn equidistant_cone(&self) -> Cone {
        let p = &self.parameters;
        let a = self.ellipsoid.semi_major_axis;
        let e2 = self.ellipsoid.eccentricity_squared();
        let (phi_1, phi_2) = (Self::get(p.parallel_1), Self::get(p.parallel_2));
        let (m1, m2) = (
            self.equidistant_conic_m(phi_1),
            self.equidistant_conic_m(phi_2),
        );
        let big_m1 = meridian_distance(a, e2, phi_1);
        let big_m2 = meridian_distance(a, e2, phi_2);
        let big_m_f = meridian_distance(a, e2, Self::get(p.origin_latitude));
        let n = a * (m1 - m2) / (big_m2 - big_m1);
        let g = m1 / n + big_m1 / a;
        Cone {
            n,
            g,
            r_f: a * g - big_m_f,
        }
    }

    /// Section 3.4.5's forward formulas, less the easting and northing at the false origin:
    /// `E = EF + r sin θ` and `N = NF + rF – r cos θ`, with `r = a G – M` and `θ = n (λ – λF)`.
    pub(super) fn equidistant_conic_forward(&self, latitude: f64, delta: f64) -> (f64, f64) {
        let a = self.ellipsoid.semi_major_axis;
        let e2 = self.ellipsoid.eccentricity_squared();
        let Cone { n, g, r_f } = self.equidistant_cone();
        let r = a * g - meridian_distance(a, e2, latitude);
        let theta = n * delta;
        (r * theta.sin(), r_f - r * theta.cos())
    }

    /// Section 3.4.5's reverse formulas: `r′` and `θ′` with the signs of both `atan2` arguments
    /// reversed for a negative `n`, `M = a G – r′`, and the latitude by the footpoint series from
    /// `μ = M / [a (1 – e²/4 – 3e⁴/64 – 5e⁶/256)]`; `λ = λF + θ′ / n`.
    pub(super) fn equidistant_conic(&self, x: f64, y: f64) -> LatLon {
        let a = self.ellipsoid.semi_major_axis;
        let e2 = self.ellipsoid.eccentricity_squared();
        let Cone { n, g, r_f } = self.equidistant_cone();
        let sign = n.signum();
        let r_prime = sign * x.hypot(r_f - y);
        let theta_prime = (sign * x).atan2(sign * (r_f - y));
        LatLon {
            latitude: footpoint_latitude(a, e2, a * g - r_prime),
            longitude: Self::get(self.parameters.origin_longitude) + theta_prime / n,
        }
    }
}
