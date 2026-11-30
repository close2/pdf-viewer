//! The ellipsoidal perspectives and the Orthographic of Guidance Note 7-2 sections 3.6.4 and
//! 3.6.5: Vertical Perspective (EPSG method 9838), its orthographic case (9839) and Orthographic
//! (9840).
//!
//! All three map a point through its topocentric coordinates `U`, `V`, `W` at the origin
//! (section 4.1.3's), and differ in what they do with them: the Orthographic and the orthographic
//! case keep `U` and `V`, the view along the origin's normal from infinitely far away, and the
//! Vertical Perspective scales them by `hV / (hV – W)`, the view from a point `hV` above the
//! origin.
//!
//! Sections 3.6.4.2 and 3.6.4.3 convert geographic 3D coordinates and call their reverse
//! "indeterminate": a grid point is a line of sight, and a height picks the point on it. A
//! position §12.10.4 states is a latitude and a longitude, so here every point is on the ellipsoid
//! (`h = 0`) in both directions, which is section 3.6.5's own reading of the orthographic case;
//! with that the reverse is determined, and is the point where the line of sight first meets the
//! ellipsoid (ADR 4092).
//!
//! What a grid point cannot hold is refused rather than folded onto another: in the forward, a
//! point whose ellipsoid normal faces away from the viewer — the far side of the outline — and in
//! the reverse, a grid point whose line of sight misses the ellipsoid (ADR 4092).

use super::{CONVERGED, LatLon, MAX_ITERATIONS, Method, Projection, Refusal};

/// The origin's quantities every formula here starts from.
struct Origin {
    /// `sin φO`.
    sin_phi: f64,
    /// `cos φO`.
    cos_phi: f64,
    /// `νO`, the prime vertical radius at the origin.
    nu: f64,
}

/// A point's topocentric coordinates at the origin, and the direction of its own ellipsoid
/// normal in the same axes.
struct Topocentric {
    /// `U`, east.
    u: f64,
    /// `V`, north.
    v: f64,
    /// `W`, up, counted from the topocentric origin at its height `hO`.
    w: f64,
    /// The point's unit normal, in the `U`, `V`, `W` axes.
    normal: [f64; 3],
}

impl Projection {
    /// The origin's sine, cosine and prime vertical radius.
    fn perspective_origin(&self) -> Origin {
        let phi = Self::get(self.parameters.origin_latitude);
        let (sin_phi, cos_phi) = phi.sin_cos();
        Origin {
            sin_phi,
            cos_phi,
            nu: self.ellipsoid.prime_vertical_radius(phi),
        }
    }

    /// Section 3.6.4.2's topocentric coordinates of a point at ellipsoidal height `height`,
    /// `delta` being λ – λO, and `hO` the origin's height (zero where the method states none):
    ///
    /// - `U = (ν + h) cos φ sin (λ – λO)`
    /// - `V = (ν + h) [sin φ cos φO – cos φ sin φO cos (λ – λO)] + e² (νO sin φO – ν sin φ) cos φO`
    /// - `W = (ν + h) [sin φ sin φO + cos φ cos φO cos (λ – λO)] + e² (νO sin φO – ν sin φ) sin φO – (νO + hO)`
    fn topocentric(&self, latitude: f64, delta: f64, height: f64) -> Topocentric {
        let e2 = self.ellipsoid.eccentricity_squared();
        let o = self.perspective_origin();
        let nu = self.ellipsoid.prime_vertical_radius(latitude);
        let (sin_phi, cos_phi) = latitude.sin_cos();
        let (sin_delta, cos_delta) = delta.sin_cos();
        let normal = [
            cos_phi * sin_delta,
            sin_phi * o.cos_phi - cos_phi * o.sin_phi * cos_delta,
            sin_phi * o.sin_phi + cos_phi * o.cos_phi * cos_delta,
        ];
        let lean = e2 * (o.nu * o.sin_phi - nu * sin_phi);
        // not a repair: the Orthographic and the orthographic case state no origin height, and
        // neither's `U` or `V` depends on it; only `W` does, which they do not use.
        let h_o = self.parameters.origin_height.unwrap_or(0.0);
        Topocentric {
            u: (nu + height) * normal[0],
            v: (nu + height) * normal[1] + lean * o.cos_phi,
            w: (nu + height) * normal[2] + lean * o.sin_phi - (o.nu + h_o),
            normal,
        }
    }

    /// The forward formulas of sections 3.6.5 (`E = FE + U`, `N = FN + V` at `h = 0`), 3.6.4.3
    /// (`E = U`, `N = V`) and 3.6.4.2 (`E = U hV / (hV – W)`, `N = V hV / (hV – W)`), less the
    /// false easting and northing; refused for a point on the far side of the outline.
    pub(super) fn perspective_forward(
        &self,
        latitude: f64,
        delta: f64,
    ) -> Result<(f64, f64), Refusal> {
        self.perspective_forward_at(latitude, delta, 0.0)
    }

    /// [`Self::perspective_forward`] at an ellipsoidal height, which the sections' worked examples
    /// state and a §12.10.4 position does not.
    pub(super) fn perspective_forward_at(
        &self,
        latitude: f64,
        delta: f64,
        height: f64,
    ) -> Result<(f64, f64), Refusal> {
        let t = self.topocentric(latitude, delta, height);
        let Some(h_v) = self.viewpoint() else {
            // Seen from infinitely far along the origin's normal: the near side is the one whose
            // own normal has a component towards the viewer.
            if t.normal[2] < 0.0 {
                return Err(self.outside());
            }
            return Ok((t.u, t.v));
        };
        // From a viewpoint at (0, 0, hV), a point is in sight where its normal has a component
        // towards the viewpoint.
        let towards = -t.u * t.normal[0] - t.v * t.normal[1] + (h_v - t.w) * t.normal[2];
        // A point level with the viewpoint is in sight only edge-on, where the scale below is
        // infinite and `forward` refuses the answer as not finite.
        if towards <= 0.0 {
            return Err(self.outside());
        }
        let scale = h_v / (h_v - t.w);
        Ok((t.u * scale, t.v * scale))
    }

    /// The Vertical Perspective's `hV`, or `None` for the two orthographic methods, whose viewer
    /// is at infinity.
    fn viewpoint(&self) -> Option<f64> {
        (self.method == Method::VerticalPerspective)
            .then(|| Self::get(self.parameters.viewpoint_height))
    }

    /// The reverse: section 3.6.5's iteration for the two orthographic methods, and for the
    /// Vertical Perspective the line of sight's first meeting with the ellipsoid. `x` and `y` are
    /// the easting and northing less the false easting and northing.
    pub(super) fn perspective_reverse(&self, x: f64, y: f64) -> Result<LatLon, Refusal> {
        if self.viewpoint().is_some() {
            self.vertical_perspective_reverse(x, y)
        } else {
            self.orthographic_reverse(x, y)
        }
    }

    /// Section 3.6.5's reverse: Newton's steps on the forward formulas through their Jacobian,
    /// until the latitude and longitude stop changing.
    ///
    /// The section seeds the steps "with the center of projection (or some better guess)". From
    /// the centre they walk over the pole and do not settle for points far round the disc (more
    /// than 90° of longitude from the centre), so the guess here is section 3.6.6's closed-form
    /// reverse at `αC = 0` and `kC = 1`, whose forward is this section's term by term; the steps
    /// then hold the answer to the section's own forward formulas (ADR 4092).
    ///
    /// - `J11 = ∂E/∂φ = –ρ sin φ sin (λ – λO)`, `J12 = ∂E/∂λ = ν cos φ cos (λ – λO)`
    /// - `J21 = ∂N/∂φ = ρ (cos φ cos φO + sin φ sin φO cos (λ – λO))`,
    ///   `J22 = ∂N/∂λ = ν sin φO cos φ sin (λ – λO)`
    /// - `D = J11 J22 – J12 J21`
    /// - `φ = φ + (J22 ΔE – J12 ΔN) / D`, `λ = λ + (–J21 ΔE + J11 ΔN) / D`
    ///
    /// A grid point off the disc has no answer, and is refused; so is an answer on the far side,
    /// which the forward refuses.
    fn orthographic_reverse(&self, x: f64, y: f64) -> Result<LatLon, Refusal> {
        let sin_phi_o = self.perspective_origin().sin_phi;
        let origin_longitude = Self::get(self.parameters.origin_longitude);
        let guess = self.orthographic_plane_reverse(x, y)?;
        let mut latitude = guess.latitude;
        let mut delta = guess.longitude - origin_longitude;
        for _ in 0..MAX_ITERATIONS {
            let t = self.topocentric(latitude, delta, 0.0);
            let nu = self.ellipsoid.prime_vertical_radius(latitude);
            let rho = self.ellipsoid.meridian_radius(latitude);
            let (sin_phi, cos_phi) = latitude.sin_cos();
            let (sin_delta, cos_delta) = delta.sin_cos();
            let j11 = -rho * sin_phi * sin_delta;
            let j12 = nu * cos_phi * cos_delta;
            let j21 = rho * t.normal[2];
            let j22 = nu * sin_phi_o * cos_phi * sin_delta;
            let d = j11 * j22 - j12 * j21;
            let (d_e, d_n) = (x - t.u, y - t.v);
            let step_latitude = (j22 * d_e - j12 * d_n) / d;
            let step_longitude = (-j21 * d_e + j11 * d_n) / d;
            if !step_latitude.is_finite() || !step_longitude.is_finite() {
                return Err(self.outside());
            }
            latitude += step_latitude;
            delta += step_longitude;
            if step_latitude.abs() < CONVERGED && step_longitude.abs() < CONVERGED {
                if latitude.abs() > std::f64::consts::FRAC_PI_2
                    || self.topocentric(latitude, delta, 0.0).normal[2] < 0.0
                {
                    return Err(self.outside());
                }
                return Ok(LatLon {
                    latitude,
                    longitude: origin_longitude + delta,
                });
            }
        }
        Err(Refusal::NoConvergence {
            method: self.method.name(),
        })
    }

    /// The Vertical Perspective's reverse at `h = 0` (ADR 4092): the line from the viewpoint
    /// `(0, 0, hV)` through the grid point `(E, N, 0)` in the topocentric axes, carried into
    /// geocentric coordinates by section 4.1.3's reverse, meets the ellipsoid
    /// `(X² + Y²)/a² + Z²/b² = 1` first at the point in sight, whose latitude and longitude are
    /// section 4.1.1's.
    ///
    /// The axes are turned so that the origin's longitude is zero, which keeps every coordinate a
    /// length near the origin's and returns the longitude as its difference from λO.
    fn vertical_perspective_reverse(&self, x: f64, y: f64) -> Result<LatLon, Refusal> {
        let a = self.ellipsoid.semi_major_axis;
        let b2 = a * a * (1.0 - self.ellipsoid.eccentricity_squared());
        let h_v = Self::get(self.parameters.viewpoint_height);
        let viewpoint = self.topocentric_to_geocentric([0.0, 0.0, h_v]);
        let through = self.topocentric_to_geocentric([x, y, 0.0]);
        let direction = [
            through[0] - viewpoint[0],
            through[1] - viewpoint[1],
            through[2] - viewpoint[2],
        ];
        let q = |p: [f64; 3], r: [f64; 3]| (p[0] * r[0] + p[1] * r[1]) / (a * a) + p[2] * r[2] / b2;
        let big_a = q(direction, direction);
        let half_b = q(viewpoint, direction);
        let c = q(viewpoint, viewpoint) - 1.0;
        let discriminant = half_b * half_b - big_a * c;
        if discriminant < 0.0 || half_b >= 0.0 {
            return Err(self.outside());
        }
        // The nearer root of `A t² + 2 B' t + C = 0`, written as `C / (–B' + √(B'² – AC))` so that
        // no two nearly equal lengths are subtracted.
        let t = c / (-half_b + discriminant.sqrt());
        let hit = [
            viewpoint[0] + t * direction[0],
            viewpoint[1] + t * direction[1],
            viewpoint[2] + t * direction[2],
        ];
        let (position, _) = self.ellipsoid.geodetic(hit);
        Ok(LatLon {
            latitude: position.latitude,
            longitude: Self::get(self.parameters.origin_longitude) + position.longitude,
        })
    }

    /// Section 4.1.3's reverse, topocentric `U`, `V`, `W` to geocentric `X`, `Y`, `Z`, in axes
    /// turned so that the origin's longitude is zero:
    ///
    /// - `X = XO – U sin λO – V sin φO cos λO + W cos φO cos λO`
    /// - `Y = YO + U cos λO – V sin φO sin λO + W cos φO sin λO`
    /// - `Z = ZO + V cos φO + W sin φO`
    fn topocentric_to_geocentric(&self, [u, v, w]: [f64; 3]) -> [f64; 3] {
        let o = self.perspective_origin();
        // not a repair: the Vertical Perspective's origin height is the Dataset's parameter 8836,
        // which a definition stating none places on the ellipsoid, as section 4.1.2's special
        // case does.
        let h_o = self.parameters.origin_height.unwrap_or(0.0);
        let origin = self.ellipsoid.geocentric(
            LatLon {
                latitude: Self::get(self.parameters.origin_latitude),
                longitude: 0.0,
            },
            h_o,
        );
        [
            origin[0] - v * o.sin_phi + w * o.cos_phi,
            origin[1] + u,
            origin[2] + v * o.cos_phi + w * o.sin_phi,
        ]
    }

    /// Whether the Vertical Perspective's viewpoint is outside the ellipsoid, which a view of it
    /// needs (ADR 4092).
    pub(super) fn viewpoint_outside(&self) -> bool {
        let a = self.ellipsoid.semi_major_axis;
        let b2 = a * a * (1.0 - self.ellipsoid.eccentricity_squared());
        let [x, y, z] =
            self.topocentric_to_geocentric([0.0, 0.0, Self::get(self.parameters.viewpoint_height)]);
        (x * x + y * y) / (a * a) + z * z / b2 > 1.0
    }
}

#[cfg(test)]
mod tests {
    use super::super::{GridPoint, Parameters};
    use super::*;
    use crate::geospatial::ellipsoid::Ellipsoid;

    /// Degrees, minutes and seconds to radians, signed by the hemisphere.
    fn dms(degrees: f64, minutes: f64, seconds: f64) -> f64 {
        degrees.signum() * (degrees.abs() + minutes / 60.0 + seconds / 3600.0).to_radians()
    }

    /// The origin, heights and point the three examples of sections 3.6.4.2, 3.6.4.3 and 3.6.5
    /// share: WGS 84, 55°N 5°E at 200 m, the viewpoint 5 900 000 m above it, and 53°48′33.82″N
    /// 2°07′46.38″E at 73 m.
    fn example(method: Method) -> Projection {
        Projection::new(
            method,
            Ellipsoid::new(6_378_137.0, 298.257_223_563).expect("WGS 84"),
            Parameters {
                origin_latitude: Some(55f64.to_radians()),
                origin_longitude: Some(5f64.to_radians()),
                origin_height: Some(200.0),
                viewpoint_height: Some(5_900_000.0),
                false_easting: Some(0.0),
                false_northing: Some(0.0),
                ..Parameters::default()
            },
        )
        .expect("the example's parameters")
    }

    fn point() -> LatLon {
        LatLon {
            latitude: dms(53.0, 48.0, 33.82),
            longitude: dms(2.0, 7.0, 46.38),
        }
    }

    /// Within half a millimetre of the grid point an example prints to the millimetre.
    fn assert_printed((easting, northing): (f64, f64), [e, n]: [f64; 2]) {
        assert!(
            (easting - e).abs() <= 0.0005 && (northing - n).abs() <= 0.0005,
            "({easting}, {northing}) against ({e}, {n})"
        );
    }

    /// Within half a thousandth of a second of each other (ADR 1587).
    fn assert_same_point(answer: LatLon, expected: LatLon) {
        let budget = (0.0005f64 / 3600.0).to_radians();
        assert!(
            (answer.latitude - expected.latitude).abs() < budget
                && (answer.longitude - expected.longitude).abs() < budget,
            "{answer:?} against {expected:?}"
        );
    }

    #[test]
    fn vertical_perspective_reproduces_its_example_at_the_points_height() {
        // Section 3.6.4.2: at 73 m the point is U = –189 013.869, V = –128 642.040,
        // W = –4 220.171, and E = –188 878.767, N = –128 550.090.
        let projection = example(Method::VerticalPerspective);
        let delta = point().longitude - 5f64.to_radians();
        let t = projection.topocentric(point().latitude, delta, 73.0);
        assert_printed((t.u, t.v), [-189_013.869, -128_642.040]);
        assert!((t.w - -4_220.171).abs() <= 0.0005, "{}", t.w);
        let grid = projection
            .perspective_forward_at(point().latitude, delta, 73.0)
            .expect("a grid point");
        assert_printed(grid, [-188_878.767, -128_550.090]);
    }

    #[test]
    fn the_orthographic_case_reproduces_its_example_at_the_points_height() {
        // Section 3.6.4.3: E = U = –189 013.869 and N = V = –128 642.040.
        let projection = example(Method::VerticalPerspectiveOrthographic);
        let delta = point().longitude - 5f64.to_radians();
        let grid = projection
            .perspective_forward_at(point().latitude, delta, 73.0)
            .expect("a grid point");
        assert_printed(grid, [-189_013.869, -128_642.040]);
    }

    #[test]
    fn orthographic_reproduces_its_example_both_ways() {
        // Section 3.6.5: E = –189 011.711, N = –128 640.567, and the reverse settles in four steps
        // on 0.9391511016 rad and 0.0371676590 rad, the point again.
        let projection = example(Method::Orthographic);
        let GridPoint { easting, northing } = projection.forward(point()).expect("a grid point");
        assert_printed((easting, northing), [-189_011.711, -128_640.567]);
        let back = projection
            .inverse(-189_011.711, -128_640.567)
            .expect("a point");
        assert_same_point(back, point());
        assert!((back.latitude - 0.939_151_101_6).abs() < 1e-10, "{back:?}");
        assert!((back.longitude - 0.037_167_659_0).abs() < 1e-10, "{back:?}");
    }

    #[test]
    fn the_two_orthographic_methods_agree_on_the_ellipsoid() {
        // Section 3.6.5: the Orthographic "is a special case of the orthographic vertical
        // perspective in which the ellipsoid height of all mapped points is zero".
        let orthographic = example(Method::Orthographic);
        let case = example(Method::VerticalPerspectiveOrthographic);
        for (latitude, longitude) in [(53.81, 2.13), (40.0, -20.0), (70.0, 60.0)] {
            let at = LatLon {
                latitude: f64::to_radians(latitude),
                longitude: f64::to_radians(longitude),
            };
            let a = orthographic.forward(at).expect("a grid point");
            let b = case.forward(at).expect("a grid point");
            assert_printed((a.easting, a.northing), [b.easting, b.northing]);
        }
    }

    #[test]
    fn each_method_returns_from_its_own_forward_on_the_ellipsoid() {
        // No section prints a reverse example at h = 0 for the perspectives: the round trip from
        // points around the example's, and out to 60° from the origin, is the test.
        for method in [
            Method::Orthographic,
            Method::VerticalPerspectiveOrthographic,
            Method::VerticalPerspective,
        ] {
            let projection = example(method);
            for (latitude, longitude) in [
                (53.809, 2.129),
                (55.0, 5.0),
                (10.0, 5.0),
                (60.0, 60.0),
                (80.0, -100.0),
                (40.0, -30.0),
            ] {
                let at = LatLon {
                    latitude: f64::to_radians(latitude),
                    longitude: f64::to_radians(longitude),
                };
                let Ok(grid) = projection.forward(at) else {
                    // The Vertical Perspective's horizon is nearer than the orthographic's.
                    assert_eq!(
                        method,
                        Method::VerticalPerspective,
                        "{latitude} {longitude}"
                    );
                    continue;
                };
                let back = projection
                    .inverse(grid.easting, grid.northing)
                    .expect("a point");
                assert_same_point(back, at);
            }
        }
    }

    #[test]
    fn the_vertical_perspective_maps_its_origin_to_the_grid_origin_on_the_ellipsoid() {
        // By hand from section 3.6.4.2: at φO, λO and h = 0, U = V = 0 and W = –hO, so
        // E = N = 0 whatever hV is; and the reverse of (0, 0) is the origin.
        let projection = example(Method::VerticalPerspective);
        let origin = LatLon {
            latitude: 55f64.to_radians(),
            longitude: 5f64.to_radians(),
        };
        let grid = projection.forward(origin).expect("a grid point");
        assert_printed((grid.easting, grid.northing), [0.0, 0.0]);
        assert_same_point(projection.inverse(0.0, 0.0).expect("a point"), origin);
    }

    #[test]
    fn the_far_side_and_off_the_disc_are_refused_and_beside_them_answered() {
        // 89.9° of normal from the origin is in sight of the orthographic view and 90.1° is not;
        // a grid point 7 000 km from the origin is off every disc here.
        let projection = example(Method::Orthographic);
        let near = LatLon {
            latitude: (55.0f64 - 89.9).to_radians(),
            longitude: 5f64.to_radians(),
        };
        let far = LatLon {
            latitude: (55.0f64 - 90.1).to_radians(),
            longitude: 5f64.to_radians(),
        };
        assert!(projection.forward(near).is_ok());
        assert!(matches!(
            projection.forward(far),
            Err(Refusal::OutsideDomain { .. })
        ));
        for method in [Method::Orthographic, Method::VerticalPerspective] {
            assert!(
                example(method).inverse(7_000_000.0, 0.0).is_err(),
                "{method:?}"
            );
        }
        // From 5 900 km up the horizon is about 62° of arc away: 70° is out of sight.
        let behind = LatLon {
            latitude: (55.0f64 - 70.0).to_radians(),
            longitude: 5f64.to_radians(),
        };
        assert!(matches!(
            example(Method::VerticalPerspective).forward(behind),
            Err(Refusal::OutsideDomain { .. })
        ));
    }

    #[test]
    fn a_viewpoint_on_or_inside_the_ellipsoid_is_refused() {
        // A viewpoint 1 000 km below the origin sees nothing of the outside it could map.
        let refused = Projection::new(
            Method::VerticalPerspective,
            Ellipsoid::new(6_378_137.0, 298.257_223_563).expect("WGS 84"),
            Parameters {
                origin_latitude: Some(0.9),
                origin_longitude: Some(0.0),
                origin_height: Some(0.0),
                viewpoint_height: Some(-1_000_000.0),
                ..Parameters::default()
            },
        );
        assert!(matches!(refused, Err(Refusal::Unsupported { .. })));
    }
}
