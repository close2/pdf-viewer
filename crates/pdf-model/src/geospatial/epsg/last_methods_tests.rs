//! `doc/todo/79`'s rows 6, 10 and 17, the three methods first printed in the July 2026 revision
//! of Guidance Note 7-2 (v74), each on its section's worked example, through the example's system
//! where the table holds it; and the southern Lambert and the two Albers examples that revision
//! added.

use super::tests::{dms, projected_of, worked_example};
use crate::geospatial::GeographicPosition;
use crate::geospatial::ellipsoid::Ellipsoid;
use crate::geospatial::projection::{LatLon, Method, Parameters, Projection};

/// GRS 1980, the ellipsoid of the Lambert 1SP variant B, Local Orthographic and first Albers
/// examples.
fn grs80() -> Ellipsoid {
    Ellipsoid::new(6_378_137.0, 298.257_222_101).expect("GRS 1980")
}

fn at(latitude_degrees: f64, longitude_degrees: f64) -> LatLon {
    LatLon {
        latitude: latitude_degrees.to_radians(),
        longitude: longitude_degrees.to_radians(),
    }
}

/// Each point through a system's forward and back again, to `within` degrees.
fn round_trip(code: i64, points: &[[f64; 2]], within: f64) {
    let system = projected_of(code);
    for &[latitude, longitude] in points {
        let [e, n] = system
            .grid(GeographicPosition {
                latitude,
                longitude,
            })
            .expect("the point projects");
        let back = system.geographic(e, n).expect("its grid point");
        let east = (back.longitude - longitude + 180.0).rem_euclid(360.0) - 180.0;
        let pole = latitude.abs() > 89.999_999;
        assert!(
            (back.latitude - latitude).abs() < within && (pole || east.abs() < within),
            "EPSG {code}: {back:?} against ({latitude}, {longitude})"
        );
    }
}

/// The Lambert 1SP variant B of section 3.4.1.3's example, its latitudes negated with `sign`.
fn ltf2004(sign: f64, natural: f64) -> Projection {
    Projection::new(
        Method::LambertConicConformal1SpVariantB,
        grs80(),
        Parameters {
            parallel_1: Some(sign * natural),
            scale: Some(1.0),
            origin_latitude: Some(sign * dms(45.0, 11.0, 0.0).to_radians()),
            origin_longitude: Some(dms(6.0, 49.0, 0.0).to_radians()),
            false_easting: Some(150_000.0),
            false_northing: Some(50_000.0),
            ..Parameters::default()
        },
    )
    .expect("the example's parameters")
}

#[test]
fn lambert_1sp_variant_b_reproduces_the_lyon_turin_example() {
    // Section 3.4.1.3's example, LTF2004(C) (EPSG 9549): 47°00′00.00″N 7°00′00.00″E is
    // (163958.366 E, 252043.307 N), and the reverse of it the same point.
    worked_example(9549, [47.0, 7.0], [163_958.366, 252_043.307], 0.0005);
}

#[test]
fn lambert_1sp_variant_b_mirrors_into_the_southern_hemisphere() {
    // "As with other conics, a negative n and r result for projections centered in the Southern
    // Hemisphere", and the reverse reverses both arguments of its atan2 there. The example's
    // cone mirrored across the equator puts the mirrored point at the same easting and at the
    // northing mirrored about NF, and back.
    let natural = dms(44.0, 22.0, 45.0).to_radians();
    let south = ltf2004(-1.0, natural);
    let grid = south.forward(at(-47.0, 7.0)).expect("a grid point");
    assert!((grid.easting - 163_958.366).abs() < 0.0005, "{grid:?}");
    assert!(
        (grid.northing - (50_000.0 - 202_043.307)).abs() < 0.0005,
        "{grid:?}"
    );
    let back = south.inverse(grid.easting, grid.northing).expect("a point");
    assert!((back.latitude - (-47f64).to_radians()).abs() < 1e-12);
    assert!((back.longitude - 7f64.to_radians()).abs() < 1e-12);
}

#[test]
fn lambert_1sp_variant_b_refuses_a_natural_origin_on_the_equator_and_answers_beside_it() {
    // `n = sin φO` is zero on the equator, where `F = mO/(n tO^n)` divides by it: the cone is a
    // cylinder the section's formulas do not reach. A natural origin a microradian either side
    // is a cone, and closes its round trip.
    assert!(ltf2004(1.0, 0.0).forward(at(47.0, 7.0)).is_err());
    for natural in [1e-6, -1e-6] {
        let cone = ltf2004(1.0, natural);
        let grid = cone.forward(at(47.0, 7.0)).expect("a grid point");
        let back = cone.inverse(grid.easting, grid.northing).expect("a point");
        assert!(
            (back.latitude - 47f64.to_radians()).abs() < 1e-9,
            "{natural}: {back:?}"
        );
        assert!(
            (back.longitude - 7f64.to_radians()).abs() < 1e-9,
            "{natural}: {back:?}"
        );
    }
}

#[test]
fn lambert_1sp_variant_b_systems_close_their_round_trips() {
    // The table's three other variant B systems, on the Danish reconstructions' ground.
    for code in [9549, 10258, 10262, 10266] {
        round_trip(code, &[[55.0, 10.0], [56.5, 12.5], [54.6, 15.1]], 1e-9);
    }
}

#[test]
fn azimuthal_equidistant_reproduces_the_equi7_europe_example() {
    // Section 3.6.3.3's example, WGS 84 / Equi7 Europe (EPSG 27704): 63°N 44°E is
    // (6840895.297 E, 3382726.731 N).
    worked_example(27704, [63.0, 44.0], [6_840_895.297, 3_382_726.731], 0.0005);
}

#[test]
fn azimuthal_equidistant_systems_close_their_round_trips_on_each_continent() {
    // The seven Equi7 systems, each on points of its continent and one far from it; Antarctica's
    // origin is the south pole, whose azimuths are measured along each point's own meridian.
    let cases: [(i64, [[f64; 2]; 3]); 7] = [
        (27701, [[8.5, 21.5], [-34.0, 18.5], [37.0, 10.0]]),
        (27702, [[-90.0, 0.0], [-77.8, 166.7], [-64.0, -60.0]]),
        (27703, [[47.0, 94.0], [1.3, 103.8], [64.0, 177.0]]),
        (27704, [[53.0, 24.0], [63.0, 44.0], [-30.0, -100.0]]),
        (27705, [[52.0, -97.5], [19.4, -99.1], [71.3, -156.8]]),
        (27706, [[-19.5, 131.5], [-43.5, 172.6], [-17.7, 178.1]]),
        (27707, [[-14.0, -60.5], [-54.8, -68.3], [10.5, -66.9]]),
    ];
    for (code, points) in cases {
        round_trip(code, &points, 1e-9);
    }
}

#[test]
fn azimuthal_equidistant_refuses_a_grid_point_past_the_cut_and_answers_inside_it() {
    // A geodesic from the origin stops being the shortest where it meets the circle of the
    // origin's opposite latitude, at an arc of π on the auxiliary sphere; no point projects
    // further out along its azimuth than that. The origin's antipode is on that circle: its grid
    // point comes back to it, and one a kilometre further out along the same azimuth is refused.
    let europe = projected_of(27704);
    let [false_easting, false_northing] = [5_837_287.82, 2_121_415.696];
    let [e, n] = europe
        .grid(GeographicPosition {
            latitude: -53.0,
            longitude: -156.0,
        })
        .expect("the antipode projects");
    let back = europe.geographic(e, n).expect("the antipode's grid point");
    assert!((back.latitude + 53.0).abs() < 1e-7, "{back:?}");
    let (x, y) = (e - false_easting, n - false_northing);
    let distance = x.hypot(y);
    let past = (distance + 1000.0) / distance;
    assert!(
        europe
            .geographic(false_easting + x * past, false_northing + y * past)
            .is_err()
    );
    let short = (distance - 1000.0) / distance;
    assert!(
        europe
            .geographic(false_easting + x * short, false_northing + y * short)
            .is_ok()
    );
}

/// Section 3.6.6's example parameters as printed, with the easting and northing at the centre
/// zero.
fn san_francisco_printed() -> Projection {
    Projection::new(
        Method::LocalOrthographic,
        grs80(),
        Parameters {
            origin_latitude: Some(dms(37.0, 37.0, 44.289).to_radians()),
            origin_longitude: Some(-dms(122.0, 23.0, 38.190).to_radians()),
            azimuth: Some(dms(27.0, 47.0, 34.0).to_radians()),
            scale: Some(0.999_996_8),
            false_easting: Some(0.0),
            false_northing: Some(0.0),
            ..Parameters::default()
        },
    )
    .expect("the example's parameters")
}

#[test]
fn local_orthographic_reproduces_its_example() {
    // Section 3.6.6's example: 37°37′33.877″N 122°23′04.700″W is (876.136 E, 98.974 N), and its
    // reverse is 0.656698927 rad and −2.136014902 rad.
    let projection = san_francisco_printed();
    let point = LatLon {
        latitude: dms(37.0, 37.0, 33.877).to_radians(),
        longitude: -dms(122.0, 23.0, 4.700).to_radians(),
    };
    // The point is printed to a thousandth of a second, 3 cm, so the forward answer is held to
    // half that on the ground; the reverse to half the point's printed thousandth of a second
    // (its printed radians, 0.656698927 and −2.136014902, are the same point to nine places).
    let grid = projection.forward(point).expect("a grid point");
    assert!((grid.easting - 876.136).abs() < 0.015, "{grid:?}");
    assert!((grid.northing - 98.974).abs() < 0.015, "{grid:?}");
    let back = projection.inverse(876.136, 98.974).expect("a point");
    let half_digit = (0.0005f64 / 3600.0).to_radians();
    assert!(
        (back.latitude - point.latitude).abs() < half_digit,
        "{back:?}"
    );
    assert!(
        (back.longitude - point.longitude).abs() < half_digit,
        "{back:?}"
    );
}

#[test]
fn local_orthographic_reproduces_its_example_through_the_san_francisco_system() {
    // NAD83(2011) / San Francisco SFO-B18 (ftUS) (EPSG 10622) is the example's system, its
    // centre and azimuth stated in decimal degrees to ten places where the section prints them
    // rounded to a thousandth of a second and a second: the two centres differ by 5e-7°, 6 cm,
    // and the azimuths by 4e-5°, so the example's grid point is held here to a decimetre, in the
    // system's US survey feet.
    let foot = 1200.0 / 3937.0;
    let system = projected_of(10622);
    let [e, n] = system
        .grid(GeographicPosition {
            latitude: dms(37.0, 37.0, 33.877),
            longitude: -dms(122.0, 23.0, 4.700),
        })
        .expect("the example's point projects");
    assert!(
        (e * foot - 876.136).abs() < 0.1 && (n * foot - 98.974).abs() < 0.1,
        "{e} {n}"
    );
    round_trip(
        10622,
        &[[37.62, -122.38], [37.7, -122.2], [37.5, -122.5]],
        1e-9,
    );
    round_trip(11390, &[[51.47, -0.45], [51.5, -0.3], [51.4, -0.6]], 1e-9);
}

#[test]
fn local_orthographic_refuses_the_far_side_and_off_the_disc_and_answers_beside_both() {
    // A point whose ellipsoid normal faces away from the centre's lies behind the outline and
    // would fold onto a point in front of it: 89.9° of normal from the centre projects, 90.1°
    // does not. In reverse, the disc's edge east of the centre is where the section's D is the
    // root of zero, about 35 m inside the semi-major axis with this centre: a kilometre inside
    // it answers and a kilometre outside is refused.
    let projection = Projection::new(
        Method::LocalOrthographic,
        grs80(),
        Parameters {
            origin_latitude: Some(0.6),
            origin_longitude: Some(0.0),
            azimuth: Some(0.0),
            scale: Some(1.0),
            ..Parameters::default()
        },
    )
    .expect("parameters");
    // Along the centre's meridian, the normals' angle is the difference of latitudes.
    let centre = 0.6f64.to_degrees();
    assert!(projection.forward(at(centre - 89.9, 0.0)).is_ok());
    assert!(projection.forward(at(centre - 90.1, 0.0)).is_err());
    let a = 6_378_137.0;
    let inside = projection.inverse(a - 1000.0, 0.0).expect("on the disc");
    let grid = projection.forward(inside).expect("its grid point");
    assert!((grid.easting - (a - 1000.0)).abs() < 1e-6 && grid.northing.abs() < 1e-6);
    assert!(projection.inverse(a + 1000.0, 0.0).is_err());
}

#[test]
fn albers_reproduces_the_great_lakes_example() {
    // Section 3.4.3's Example 1, NAD83 / Great Lakes Albers (EPSG 3174): 42°45′N 78°45′W is
    // (1466493.492 E, 702903.006 N).
    worked_example(3174, [42.75, -78.75], [1_466_493.492, 702_903.006], 0.0005);
}

#[test]
fn albers_reproduces_the_southern_hemisphere_example() {
    // Section 3.4.3's Example 2 on GRS 1967 Modified: 18°30′02.016″S 46°00′01.538″W is
    // (1408623.196 E, 1507641.482 N), the reverse reversing its atan2's arguments as n is
    // negative.
    let projection = Projection::new(
        Method::AlbersEqualArea,
        Ellipsoid::new(6_378_160.0, 298.25).expect("GRS 1967 Modified"),
        Parameters {
            origin_latitude: Some((-32f64).to_radians()),
            origin_longitude: Some((-60f64).to_radians()),
            parallel_1: Some((-5f64).to_radians()),
            parallel_2: Some((-42f64).to_radians()),
            false_easting: Some(0.0),
            false_northing: Some(0.0),
            ..Parameters::default()
        },
    )
    .expect("the example's parameters");
    let point = LatLon {
        latitude: -dms(18.0, 30.0, 2.016).to_radians(),
        longitude: -dms(46.0, 0.0, 1.538).to_radians(),
    };
    // The point is printed to a thousandth of a second, 3 cm on the ground, and the formulas give
    // (1408623.193, 1507641.488) from it as printed: the forward answer is held to half that
    // digit, the reverse to the printed thousandth of a second (ADR 3924).
    let grid = projection.forward(point).expect("a grid point");
    assert!((grid.easting - 1_408_623.196).abs() < 0.015, "{grid:?}");
    assert!((grid.northing - 1_507_641.482).abs() < 0.015, "{grid:?}");
    let back = projection
        .inverse(1_408_623.196, 1_507_641.482)
        .expect("a point");
    let second = (0.001f64 / 3600.0).to_radians();
    assert!((back.latitude - point.latitude).abs() < second, "{back:?}");
    assert!(
        (back.longitude - point.longitude).abs() < second,
        "{back:?}"
    );
}

#[test]
fn lambert_2sp_reproduces_the_southern_vicgrid_example() {
    // Section 3.4.1.1's Example 2, AGD66 / Vicgrid66 (EPSG 3110), a southern cone whose reverse
    // reverses both arguments of its atan2: 37°45′S 144°45′E is (2477968.963 E, 4416742.535 N),
    // held to half the point's printed thousandth of a second on the ground.
    worked_example(
        3110,
        [-37.75, 144.75],
        [2_477_968.963, 4_416_742.535],
        0.015,
    );
}
