//! Local Orthographic, EPSG method 1130, Guidance Note 7-2 section 3.6.6: the ellipsoidal
//! Orthographic of section 3.6.5 centred at a projection centre, turned by an azimuth and scaled
//! there, "used to align the grid axes with local infrastructure".
//!
//! The section calls it "an infinite perspective vertical projection of the ellipsoid centered at
//! a given latitude and longitude": a point goes to the plane through the centre normal to the
//! ellipsoid there, along that normal. `Xp` and `Yp` are the east and north components of the
//! point's position from the centre, the third (up) component being dropped, so a point on the
//! hemisphere facing away from the viewer lands on the disc a point facing it already occupies.
//! The section does not draw that line; the forward refuses a point whose own ellipsoid normal
//! faces away from the centre's — the ellipsoid's outline seen along the centre's normal — and the
//! reverse a grid point off the disc, where the section's `D` is the root of a negative number
//! (ADR 3923).

use super::{LatLon, Projection, Refusal};

/// The quantities the forward starts from: the centre `φC` as its sine and cosine, its prime
/// vertical radius `νC`, and the turn `αC` as its sine and cosine.
struct Centre {
    /// `sin φC`.
    sin_phi: f64,
    /// `cos φC`.
    cos_phi: f64,
    /// `νC = a / (1 − e² sin² φC)^½`.
    nu: f64,
    /// `sin αC`.
    sin_alpha: f64,
    /// `cos αC`.
    cos_alpha: f64,
    /// `kC`.
    scale: f64,
}

impl Projection {
    /// Section 3.6.6's parameters at the projection centre.
    fn local_centre(&self) -> Centre {
        let p = &self.parameters;
        let phi = Self::get(p.origin_latitude);
        let (sin_phi, cos_phi) = phi.sin_cos();
        let (sin_alpha, cos_alpha) = Self::get(p.azimuth).sin_cos();
        Centre {
            sin_phi,
            cos_phi,
            nu: self.ellipsoid.prime_vertical_radius(phi),
            sin_alpha,
            cos_alpha,
            scale: Self::get(p.scale),
        }
    }

    /// Section 3.6.6's forward formulas, `delta` being λ − λC, less the easting and northing at
    /// the projection centre; refused for a point on the far side of the outline.
    ///
    /// - `Xp = ν cos(φ) sin(λ – λC)`
    /// - `Yp = –sin(φC) [ν cos(φ) cos(λ – λC) – νC cos(φC)] + cos(φC) [ν (1 – e²) sin(φ) – νC (1 – e²) sin(φC)]`
    /// - `E = EC + kC [cos(αC) Xp – sin(αC) Yp]`
    /// - `N = NC + kC [sin(αC) Xp + cos(αC) Yp]`
    pub(super) fn local_orthographic_forward(
        &self,
        latitude: f64,
        delta: f64,
    ) -> Result<(f64, f64), Refusal> {
        let e2 = self.ellipsoid.eccentricity_squared();
        let c = self.local_centre();
        let (sin_phi, cos_phi) = latitude.sin_cos();
        let (sin_delta, cos_delta) = delta.sin_cos();
        // The cosine of the angle between the two ellipsoid normals, the point's and the
        // centre's: negative on the far side of the outline.
        if c.sin_phi * sin_phi + c.cos_phi * cos_phi * cos_delta < 0.0 {
            return Err(self.outside());
        }
        let nu = self.ellipsoid.prime_vertical_radius(latitude);
        let x_p = nu * cos_phi * sin_delta;
        let y_p = -c.sin_phi * (nu * cos_phi * cos_delta - c.nu * c.cos_phi)
            + c.cos_phi * (nu * (1.0 - e2) * sin_phi - c.nu * (1.0 - e2) * c.sin_phi);
        Ok((
            c.scale * (c.cos_alpha * x_p - c.sin_alpha * y_p),
            c.scale * (c.sin_alpha * x_p + c.cos_alpha * y_p),
        ))
    }

    /// Section 3.6.6's reverse formulas, `x` and `y` being the easting and northing less the
    /// easting and northing at the projection centre; refused off the disc.
    pub(super) fn local_orthographic_reverse(&self, x: f64, y: f64) -> Result<LatLon, Refusal> {
        let c = self.local_centre();
        let x_p = (c.cos_alpha * x + c.sin_alpha * y) / c.scale;
        let y_p = (-c.sin_alpha * x + c.cos_alpha * y) / c.scale;
        self.orthographic_plane_reverse(x_p, y_p)
    }

    /// Section 3.6.6's reverse from the unturned, unscaled plane coordinates `Xp` and `Yp` about
    /// the centre φC, λC — which is section 3.6.5's Orthographic, whose forward formulas are
    /// section 3.6.6's at `αC = 0` and `kC = 1` term by term; refused off the disc.
    ///
    /// - `B = 1 – e² cos²(φC)`
    /// - `C = Yp – νC sin(φC) cos(φC) + νC (1 – e²) cos(φC) sin(φC)`
    /// - `D = {(1 – e²) [(a² – Xp²) (1 – e² cos²(φC)) – C²]}^½`
    /// - `Xg = [–C sin(φC) + D cos(φC)] / B, Yg = Xp, Zg = [C cos(φC) (1 – e²) + D sin(φC)] / B`
    /// - `φ = atan2(Zg, (1 – e²) [Xg² + Yg²]^½), λ = λC + atan2(Yg, Xg)`
    pub(super) fn orthographic_plane_reverse(&self, x_p: f64, y_p: f64) -> Result<LatLon, Refusal> {
        let a = self.ellipsoid.semi_major_axis;
        let e2 = self.ellipsoid.eccentricity_squared();
        let phi = Self::get(self.parameters.origin_latitude);
        let (sin_phi, cos_phi) = phi.sin_cos();
        let nu = self.ellipsoid.prime_vertical_radius(phi);
        let b = 1.0 - e2 * cos_phi * cos_phi;
        let c_term = y_p - nu * sin_phi * cos_phi + nu * (1.0 - e2) * cos_phi * sin_phi;
        let radicand = (1.0 - e2) * ((a * a - x_p * x_p) * b - c_term * c_term);
        if radicand < 0.0 {
            return Err(self.outside());
        }
        let d = radicand.sqrt();
        let x_g = (-c_term * sin_phi + d * cos_phi) / b;
        let y_g = x_p;
        let z_g = (c_term * cos_phi * (1.0 - e2) + d * sin_phi) / b;
        Ok(LatLon {
            latitude: z_g.atan2((1.0 - e2) * x_g.hypot(y_g)),
            longitude: Self::get(self.parameters.origin_longitude) + y_g.atan2(x_g),
        })
    }
}
