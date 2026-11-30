//! The methods Guidance Note 7-2 v74 prints that no carried EPSG system states (ADR 4091), each
//! read from a `/WKT` string as §12.10.4 names it — by its EPSG identifier and by its name — on
//! its section's worked example where the section prints one, and where it prints none on the
//! round trip and a point derived by hand from its formulas; and the oblique stereographic
//! centred south of the equator (ADR 4094).

use super::tests::{dms, projected_wkt};
use crate::geospatial::ellipsoid::Ellipsoid;
use crate::geospatial::projection::{LatLon, Method, Parameters, Projection};
use crate::geospatial::system::{ProjectedSystem, from_wkt};
use crate::geospatial::{GeographicPosition, Refusal};

/// The WGS 84 base of the newer form, which the examples of sections 3.6.5 and 3.5.5.2 share.
const WGS84: &str = r#"BASEGEOGCRS["WGS 84",DATUM["World Geodetic System 1984",ELLIPSOID["WGS 84",6378137,298.257223563]],PRIMEM["Greenwich",0],ANGLEUNIT["degree",0.0174532925199433]]"#;

/// A projected system's forward answer within `grid` of the printed easting and northing, and
/// its reverse of the printed grid point within a thousandth of a second of the point.
fn example(system: &ProjectedSystem, [latitude, longitude]: [f64; 2], [e, n]: [f64; 2], grid: f64) {
    let [easting, northing] = system
        .grid(GeographicPosition {
            latitude,
            longitude,
        })
        .expect("the example's point projects");
    assert!(
        (easting - e).abs() < grid && (northing - n).abs() < grid,
        "({easting}, {northing}) against ({e}, {n})"
    );
    let back = system.geographic(e, n).expect("the example's grid point");
    let second = 0.001 / 3600.0;
    assert!(
        (back.latitude - latitude).abs() < second && (back.longitude - longitude).abs() < second,
        "{back:?} against ({latitude}, {longitude})"
    );
}

/// Each point through a system's forward and back again, to `within` degrees.
fn round_trip(system: &ProjectedSystem, points: &[[f64; 2]], within: f64) {
    for &[latitude, longitude] in points {
        let [e, n] = system
            .grid(GeographicPosition {
                latitude,
                longitude,
            })
            .expect("the point projects");
        let back = system.geographic(e, n).expect("its grid point");
        assert!(
            (back.latitude - latitude).abs() < within
                && (back.longitude - longitude).abs() < within,
            "{back:?} against ({latitude}, {longitude})"
        );
    }
}

#[test]
fn orthographic_reproduces_its_example_by_identifier_and_by_name() {
    // Section 3.6.5's example: WGS 84, origin 55°N 5°E, FE = FN = 0; 53°48′33.82″N 2°07′46.38″E
    // is (–189 011.711, –128 640.567), and the reverse of that is the point. The newer form names
    // the method by its identifier; ESRI's older form by its name and its own parameter names.
    let newer = format!(
        r#"PROJCRS["WGS 84 / Orthographic example",{WGS84},CONVERSION["Orthographic example",METHOD["Orthographic",ID["EPSG",9840]],PARAMETER["Latitude of natural origin",55,ANGLEUNIT["degree",0.0174532925199433],ID["EPSG",8801]],PARAMETER["Longitude of natural origin",5,ANGLEUNIT["degree",0.0174532925199433],ID["EPSG",8802]],PARAMETER["False easting",0,LENGTHUNIT["metre",1],ID["EPSG",8806]],PARAMETER["False northing",0,LENGTHUNIT["metre",1],ID["EPSG",8807]]],CS[Cartesian,2],AXIS["(E)",east],AXIS["(N)",north],LENGTHUNIT["metre",1]]"#
    );
    let older = r#"PROJCS["Orthographic example",GEOGCS["GCS_WGS_1984",DATUM["D_WGS_1984",SPHEROID["WGS_1984",6378137.0,298.257223563]],PRIMEM["Greenwich",0.0],UNIT["Degree",0.0174532925199433]],PROJECTION["Orthographic"],PARAMETER["False_Easting",0.0],PARAMETER["False_Northing",0.0],PARAMETER["Longitude_Of_Center",5.0],PARAMETER["Latitude_Of_Center",55.0],UNIT["Meter",1.0]]"#;
    for text in [newer.as_str(), older] {
        example(
            &projected_wkt(text),
            [dms(53.0, 48.0, 33.82), dms(2.0, 7.0, 46.38)],
            [-189_011.711, -128_640.567],
            0.0015,
        );
    }
}

#[test]
fn equidistant_conic_reproduces_its_example_by_identifier_and_by_esri_name() {
    // Section 3.4.5's example: Clarke 1866 (a = 6378206.4 m, b = 6356583.8 m), false origin 23°N
    // 96°W, standard parallels 29°30′N and 45°30′N, EF = NF = 0; 35°N 75°W is (1885051.86,
    // 1540507.64), and the reverse of that is the point.
    let inverse_flattening = 6_378_206.4 / (6_378_206.4 - 6_356_583.8);
    let newer = format!(
        r#"PROJCRS["Equidistant Conic example",BASEGEOGCRS["NAD27",DATUM["North American Datum 1927",ELLIPSOID["Clarke 1866",6378206.4,{inverse_flattening}]],ANGLEUNIT["degree",0.0174532925199433]],CONVERSION["example",METHOD["Equidistant Conic",ID["EPSG",1119]],PARAMETER["Latitude of false origin",23,ID["EPSG",8821]],PARAMETER["Longitude of false origin",-96,ID["EPSG",8822]],PARAMETER["Latitude of 1st standard parallel",29.5,ID["EPSG",8823]],PARAMETER["Latitude of 2nd standard parallel",45.5,ID["EPSG",8824]],PARAMETER["Easting at false origin",0,ID["EPSG",8826]],PARAMETER["Northing at false origin",0,ID["EPSG",8827]]],CS[Cartesian,2],AXIS["(E)",east],AXIS["(N)",north],LENGTHUNIT["metre",1]]"#
    );
    let older = format!(
        r#"PROJCS["Equidistant Conic example",GEOGCS["GCS_North_American_1927",DATUM["D_North_American_1927",SPHEROID["Clarke_1866",6378206.4,{inverse_flattening}]],PRIMEM["Greenwich",0.0],UNIT["Degree",0.0174532925199433]],PROJECTION["Equidistant_Conic"],PARAMETER["False_Easting",0.0],PARAMETER["False_Northing",0.0],PARAMETER["Central_Meridian",-96.0],PARAMETER["Standard_Parallel_1",29.5],PARAMETER["Standard_Parallel_2",45.5],PARAMETER["Latitude_Of_Origin",23.0],UNIT["Meter",1.0]]"#
    );
    for text in [newer.as_str(), older.as_str()] {
        example(
            &projected_wkt(text),
            [35.0, -75.0],
            [1_885_051.86, 1_540_507.64],
            0.005,
        );
    }
}

/// The section 3.4.5 example's cone with its parallels and false origin at `sign` times their
/// latitudes.
fn conic(sign: f64, parallels: [f64; 2]) -> Result<Projection, Refusal> {
    Projection::new(
        Method::EquidistantConic,
        Ellipsoid::new(6_378_206.4, 6_378_206.4 / (6_378_206.4 - 6_356_583.8))
            .expect("Clarke 1866"),
        Parameters {
            origin_latitude: Some((sign * 23.0f64).to_radians()),
            origin_longitude: Some(-96f64.to_radians()),
            parallel_1: Some((sign * parallels[0]).to_radians()),
            parallel_2: Some((sign * parallels[1]).to_radians()),
            false_easting: Some(0.0),
            false_northing: Some(0.0),
            ..Parameters::default()
        },
    )
}

#[test]
fn equidistant_conic_mirrors_into_the_southern_hemisphere() {
    // No example is printed for a negative n. By hand from the section's formulas: reflecting
    // every latitude negates M, keeps m, and so negates n, G, rF, r and θ; E = r sin θ is
    // unchanged and N = rF – r cos θ is negated. The reverse takes section 3.4.5's sign-reversed
    // atan2, and returns the point.
    let north = conic(1.0, [29.5, 45.5]).expect("a cone");
    let south = conic(-1.0, [29.5, 45.5]).expect("a cone");
    let at = |latitude: f64| LatLon {
        latitude: latitude.to_radians(),
        longitude: -75f64.to_radians(),
    };
    let n = north.forward(at(35.0)).expect("a grid point");
    let s = south.forward(at(-35.0)).expect("a grid point");
    assert!((n.easting - s.easting).abs() < 1e-6, "{n:?} {s:?}");
    assert!((n.northing + s.northing).abs() < 1e-6, "{n:?} {s:?}");
    let back = south.inverse(s.easting, s.northing).expect("a point");
    let budget = (0.0005f64 / 3600.0).to_radians();
    assert!(
        (back.latitude - at(-35.0).latitude).abs() < budget,
        "{back:?}"
    );
    assert!(
        (back.longitude - at(-35.0).longitude).abs() < budget,
        "{back:?}"
    );
}

#[test]
fn equidistant_conic_refuses_parallels_that_state_no_cone_and_answers_beside_them() {
    // One parallel twice is nought over nought in section 3.4.5's n, and two either side of the
    // equator at one distance give n = 0; the section prints a formula for neither (ADR 4093).
    for parallels in [[30.0, 30.0], [30.0, -30.0]] {
        assert!(
            matches!(conic(1.0, parallels), Err(Refusal::Unsupported { .. })),
            "{parallels:?}"
        );
    }
    assert!(conic(1.0, [30.0, 30.001]).is_ok());
    assert!(conic(1.0, [30.0, -29.999]).is_ok());
}

#[test]
fn mercator_variant_c_reproduces_its_example() {
    // Section 3.5.1's third example: Krassowsky 1940, φ1 = φF = 42°N, λF = 51°E, EF = NF = 0;
    // 53°N 53°E is (165704.29, 1351950.22), and the reverse of that is the point.
    let text = r#"PROJCRS["Mercator variant C example",BASEGEOGCRS["Pulkovo 1942",DATUM["Pulkovo 1942",ELLIPSOID["Krassowsky 1940",6378245,298.3]],ANGLEUNIT["degree",0.0174532925199433]],CONVERSION["example",METHOD["Mercator (variant C)",ID["EPSG",1108]],PARAMETER["Latitude of 1st standard parallel",42,ID["EPSG",8823]],PARAMETER["Latitude of false origin",42,ID["EPSG",8821]],PARAMETER["Longitude of false origin",51,ID["EPSG",8822]],PARAMETER["Easting at false origin",0,ID["EPSG",8826]],PARAMETER["Northing at false origin",0,ID["EPSG",8827]]],CS[Cartesian,2],AXIS["(E)",east],AXIS["(N)",north],LENGTHUNIT["metre",1]]"#;
    example(
        &projected_wkt(text),
        [53.0, 53.0],
        [165_704.29, 1_351_950.22],
        0.005,
    );
    // By name, as the Dataset writes it.
    let by_name = text.replace(r#",ID["EPSG",1108]"#, "");
    assert_eq!(
        projected_wkt(&by_name).projection.method,
        Method::MercatorVariantC
    );
}

/// Section 3.5.5.2's method in the newer form, its axes in `unit`.
fn pseudo_plate_carree(unit: &str) -> String {
    format!(
        r#"PROJCRS["WGS 84 / Pseudo Plate Carree",{WGS84},CONVERSION["Pseudo Plate Carree",METHOD["Pseudo Plate Carree",ID["EPSG",9825]]],CS[Cartesian,2],AXIS["(X)",east],AXIS["(Y)",north]{unit}]"#
    )
}

#[test]
fn pseudo_plate_carree_is_the_longitude_and_the_latitude_in_the_systems_unit() {
    // The section prints no example. By hand from `X = λ` and `Y = φ`, the origin at 0°, 0°:
    // 12.5°N 30.25°W is (–30.25, 12.5) in degrees, and (–0.52796, 0.21817) in radians.
    let degrees = projected_wkt(&pseudo_plate_carree(
        r#",ANGLEUNIT["degree",0.0174532925199433]"#,
    ));
    let at = GeographicPosition {
        latitude: 12.5,
        longitude: -30.25,
    };
    let [x, y] = degrees.grid(at).expect("a grid point");
    assert!(
        (x - -30.25).abs() < 1e-12 && (y - 12.5).abs() < 1e-12,
        "{x} {y}"
    );
    let radians = projected_wkt(&pseudo_plate_carree(r#",ANGLEUNIT["radian",1]"#));
    let [x, y] = radians.grid(at).expect("a grid point");
    assert!(
        (x - -30.25f64.to_radians()).abs() < 1e-15 && (y - 12.5f64.to_radians()).abs() < 1e-15,
        "{x} {y}"
    );
    round_trip(
        &degrees,
        &[[12.5, -30.25], [-89.0, 179.0], [0.0, 0.0]],
        1e-12,
    );
    // An axis in metres, or in no stated unit, is no angle this method's coordinates can be in.
    for unit in [r#",LENGTHUNIT["metre",1]"#, ""] {
        assert!(
            matches!(
                from_wkt(&pseudo_plate_carree(unit)),
                Err(Refusal::Missing { .. })
            ),
            "{unit}"
        );
    }
}

#[test]
fn the_perspectives_read_from_wkt_by_identifier_and_return_from_their_forward() {
    // Sections 3.6.4.2 and 3.6.4.3's example origin, 55°N 5°E at 200 m, the viewpoint
    // 5 900 000 m above it; neither section prints an example at h = 0, the ellipsoid's surface a
    // §12.10.4 position is on (ADR 4092), so the round trip is the test, and the forward of the
    // origin, which is (0, 0) by hand from both sections' U and V.
    let parameters = r#"PARAMETER["Latitude of topocentric origin",55,ID["EPSG",8834]],PARAMETER["Longitude of topocentric origin",5,ID["EPSG",8835]],PARAMETER["Ellipsoidal height of topocentric origin",200,ID["EPSG",8836]]"#;
    for (method, viewpoint) in [
        (
            r#"METHOD["Vertical Perspective",ID["EPSG",9838]]"#,
            r#",PARAMETER["Viewpoint height",5900000,ID["EPSG",8840]]"#,
        ),
        (
            r#"METHOD["Vertical Perspective (orthographic case)",ID["EPSG",9839]]"#,
            "",
        ),
    ] {
        let text = format!(
            r#"PROJCRS["perspective example",{WGS84},CONVERSION["example",{method},{parameters}{viewpoint}],CS[Cartesian,2],AXIS["(E)",east],AXIS["(N)",north],LENGTHUNIT["metre",1]]"#
        );
        let system = projected_wkt(&text);
        let [e, n] = system
            .grid(GeographicPosition {
                latitude: 55.0,
                longitude: 5.0,
            })
            .expect("the origin projects");
        assert!(e.abs() < 1e-6 && n.abs() < 1e-6, "{method}: {e} {n}");
        round_trip(
            &system,
            &[[53.809, 2.129], [50.0, 10.0], [60.0, -5.0], [30.0, 20.0]],
            1e-9,
        );
    }
}

#[test]
fn oblique_stereographic_centred_south_of_the_equator_is_the_northern_grid_mirrored() {
    // Section 3.6.1.1's sign reversal for a southern centre, read as the reflection in the
    // equator (ADR 4094): GRS 1980, φO = –33°, λO = 18°, kO = 1, FE = FN = 0. The grid point of
    // 34°S 19°E is that of 34°N 19°E about φO = +33°, its northing negated, and its reverse is the
    // point within half a thousandth of a second.
    let centred = |latitude: f64| {
        Projection::new(
            Method::ObliqueStereographic,
            Ellipsoid::new(6_378_137.0, 298.257_222_101).expect("GRS 1980"),
            Parameters {
                origin_latitude: Some(latitude.to_radians()),
                origin_longitude: Some(18f64.to_radians()),
                scale: Some(1.0),
                false_easting: Some(0.0),
                false_northing: Some(0.0),
                ..Parameters::default()
            },
        )
        .expect("a southern centre is evaluated")
    };
    let (south, north) = (centred(-33.0), centred(33.0));
    let at = |latitude: f64| LatLon {
        latitude: latitude.to_radians(),
        longitude: 19f64.to_radians(),
    };
    let s = south.forward(at(-34.0)).expect("a grid point");
    let n = north.forward(at(34.0)).expect("a grid point");
    assert!((s.easting - n.easting).abs() < 1e-6, "{s:?} {n:?}");
    assert!((s.northing + n.northing).abs() < 1e-6, "{s:?} {n:?}");
    // South of the centre is south on the grid.
    assert!(s.northing < 0.0, "{s:?}");
    let budget = (0.0005f64 / 3600.0).to_radians();
    for (latitude, longitude) in [(-34.0, 19.0), (-20.0, 30.0), (-60.0, -10.0), (-33.0, 18.0)] {
        let point = LatLon {
            latitude: f64::to_radians(latitude),
            longitude: f64::to_radians(longitude),
        };
        let grid = south.forward(point).expect("a grid point");
        let back = south.inverse(grid.easting, grid.northing).expect("a point");
        assert!(
            (back.latitude - point.latitude).abs() < budget
                && (back.longitude - point.longitude).abs() < budget,
            "{back:?} against {point:?}"
        );
    }
}
