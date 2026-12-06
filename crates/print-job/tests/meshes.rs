//! §8.7.4.5.5 to §8.7.4.5.8's mesh shadings written as triangles filled by ECMA-388's linear
//! gradient brushes inside an aliased `VisualBrush` (ADRs 4702 to 4704), read back within `check`'s
//! one level; the meshes no such brush states within it named as regions.
//!
//! The expected values follow from the clauses: §8.7.4.5.5's linear interpolation within a
//! triangle is an affine function, a parametric one varies along one direction and so is a linear
//! brush exactly, and a colour one is a linear brush where its colours lie on one line in colour
//! space within ADR 4509's quarter level — which, with section 15.2's half level at a stop, stays
//! under ADR 4448's [`check::LEVEL_BOUND`].
#![expect(
    clippy::expect_used,
    reason = "test code: a fixture that does not write must fail loudly"
)]

use std::sync::Arc;

use pdf_render::paint::{BlendMode, Color, Paint};
use pdf_render::{
    Command, Corners, DisplayList, FillRule, PatchCorners, PatchMesh, Path, PathCommand, Point,
    Ramp, Rect, Shading, ShadingKind, Size, Stop, SurfacePatch, TargetSpec, Transform, Triangle,
};
use print_job::check::{self, ReadBack};
use print_job::ticket::Ticket;
use print_job::xps::{self, Construct, Limits, PageToWrite, Written};

fn page() -> DisplayList {
    let mut list = DisplayList::new(Size::new(200.0, 100.0));
    list.set_content_clip(Rect::from_corners(
        Point::new(0.0, 0.0),
        Point::new(200.0, 100.0),
    ));
    list
}

fn target(list: &DisplayList) -> TargetSpec {
    TargetSpec::for_page(list, 150.0 / 72.0, 1 << 26).expect("a small page has a target")
}

fn rectangle(x0: f32, y0: f32, x1: f32, y1: f32) -> Path {
    let mut path = Path::new();
    path.push(PathCommand::MoveTo(Point::new(x0, y0)));
    path.push(PathCommand::LineTo(Point::new(x1, y0)));
    path.push(PathCommand::LineTo(Point::new(x1, y1)));
    path.push(PathCommand::LineTo(Point::new(x0, y1)));
    path.push(PathCommand::Close);
    path
}

fn three(alpha: f32) -> Ramp {
    Ramp {
        stops: [
            (0.0, Color::rgba(0.9, 0.1, 0.2, alpha)),
            (0.4, Color::rgba(0.2, 0.8, 0.3, alpha)),
            (1.0, Color::rgba(0.1, 0.2, 0.95, alpha)),
        ]
        .into_iter()
        .map(|(at, colour)| Stop { at, colour })
        .collect(),
    }
}

/// Two triangles splitting the rectangle `x0..x1` by `y0..y1` along its diagonal, their corners
/// the four `corners` in the order (x0, y0), (x1, y0), (x1, y1), (x0, y1).
fn split<T: Copy>(
    (x0, y0, x1, y1): (f32, f32, f32, f32),
    corners: [T; 4],
    make: fn([T; 3]) -> Corners,
) -> [Triangle; 2] {
    let points = [
        Point::new(x0, y0),
        Point::new(x1, y0),
        Point::new(x1, y1),
        Point::new(x0, y1),
    ];
    [
        Triangle {
            points: [points[0], points[1], points[2]],
            corners: make([corners[0], corners[1], corners[2]]),
        },
        Triangle {
            points: [points[0], points[2], points[3]],
            corners: make([corners[0], corners[2], corners[3]]),
        },
    ]
}

fn mesh(triangles: &[Triangle], ramp: Option<Ramp>, placed: Transform) -> Paint {
    Paint::Shading(Arc::new(Shading {
        kind: Arc::new(ShadingKind::Mesh {
            triangles: triangles.into(),
            patches: None,
            ramp,
        }),
        transform: placed,
        background: None,
        anti_alias: false,
    }))
}

fn fill(paint: Paint, transform: Transform) -> Command {
    Command::Fill {
        path: Arc::new(rectangle(0.0, 0.0, 200.0, 100.0)),
        transform,
        fill_rule: FillRule::NonZero,
        paint,
        clip: None,
        mask: None,
        blend: BlendMode::Normal,
    }
}

fn written(list: &DisplayList) -> Written {
    xps::write(
        &[PageToWrite {
            list,
            target: target(list),
            glyphs: &[],
            images: &[],
            colours: &[],
        }],
        &Ticket::default(),
        &xps::Options::default(),
    )
    .expect("the job writes")
}

fn round_trip(list: &DisplayList) -> (Written, ReadBack) {
    let written = written(list);
    let read = xps::read(&written.package, &Limits::default()).expect("the package reads back");
    let compared = check::read_back(list, &read[0], target(list)).expect("both draw");
    (written, compared)
}

/// Written as markup, with no region, and drawn within the level.
fn exact(list: &DisplayList) -> ReadBack {
    let (written, compared) = round_trip(list);
    assert!(
        written.fallbacks.is_empty(),
        "a mesh of linear brushes needs no region: {:?}",
        written.fallbacks
    );
    assert!(compared.within_bound(), "{compared:?}");
    assert!(compared.keeps_every_mark(), "{compared:?}");
    assert!(compared.inked > 0, "the fixture drew something");
    compared
}

fn regions(list: &DisplayList) -> Vec<Construct> {
    let (written, compared) = round_trip(list);
    assert!(compared.within_bound(), "{compared:?}");
    written
        .fallbacks
        .iter()
        .map(|region| region.construct)
        .collect()
}

/// §8.7.4.5.5 with a `/Function`: the parameter is interpolated and the ramp read after, so each
/// triangle is a linear brush along the parameter's gradient whatever the ramp's shape — here
/// under a shear, where the brush's line must be measured in the list's space.
#[test]
fn a_parametric_triangle_mesh_under_a_shear_is_linear_brushes() {
    let triangles = split(
        (20.0, 10.0, 180.0, 90.0),
        [0.0_f32, 0.3, 1.0, 0.6],
        Corners::Parameters,
    );
    let shear = Transform {
        a: 1.0,
        b: 0.0,
        c: 0.4,
        d: 0.8,
        e: -10.0,
        f: 5.0,
    };
    let mut list = page();
    list.push(fill(
        mesh(&triangles, Some(three(1.0)), shear),
        Transform::IDENTITY,
    ));
    exact(&list);
}

/// §8.7.4.5.5 with colours on one line — greys — and one alpha, which crosses as the path's
/// `Opacity`; the canvas is aliased, so the shared edge has no seam.
#[test]
fn a_grey_colour_mesh_with_alpha_is_two_stop_brushes_on_an_aliased_canvas() {
    let grey = |value: f32| Color::rgba(value, value, value, 0.6);
    let triangles = split(
        (20.0, 10.0, 180.0, 90.0),
        [grey(0.1), grey(0.9), grey(0.4), grey(0.7)],
        Corners::Colours,
    );
    let mut list = page();
    list.push(fill(
        mesh(&triangles, None, Transform::IDENTITY),
        Transform::IDENTITY,
    ));
    let written = written(&list);
    let read = xps::read(&written.package, &Limits::default()).expect("the package reads back");
    let meshes = read[0]
        .commands()
        .iter()
        .filter(|command| {
            matches!(command, Command::Fill { paint: Paint::Shading(shading), .. }
                if matches!(shading.kind.as_ref(), ShadingKind::Mesh { .. }))
        })
        .count();
    assert_eq!(meshes, 1, "the aliased canvas reads back as one mesh");
    exact(&list);
}

/// Colours not on one line are cut by their edges' midpoints until each piece's are, within a
/// quarter level: a small triangle whose colours differ a little needs a few cuts.
#[test]
fn a_colour_triangle_off_a_line_is_cut_until_its_pieces_are_on_one() {
    let triangles = [Triangle {
        points: [
            Point::new(40.0, 20.0),
            Point::new(70.0, 20.0),
            Point::new(40.0, 50.0),
        ],
        corners: Corners::Colours([
            Color::rgb(0.5, 0.5, 0.5),
            Color::rgb(0.53, 0.5, 0.5),
            Color::rgb(0.5, 0.53, 0.5),
        ]),
    }];
    let mut list = page();
    list.push(fill(
        mesh(&triangles, None, Transform::IDENTITY),
        Transform::IDENTITY,
    ));
    exact(&list);
}

/// Red, green and blue at the corners of a page-sized triangle are as far from a line as colours
/// go: no number of cuts the job's bound allows brings them within a quarter level, and the mesh
/// is the oracle's region (ADR 4702 point 4).
#[test]
fn a_page_of_primaries_is_a_named_region() {
    let triangles = [Triangle {
        points: [
            Point::new(10.0, 10.0),
            Point::new(190.0, 10.0),
            Point::new(100.0, 90.0),
        ],
        corners: Corners::Colours([
            Color::rgb(1.0, 0.0, 0.0),
            Color::rgb(0.0, 1.0, 0.0),
            Color::rgb(0.0, 0.0, 1.0),
        ]),
    }];
    let mut list = page();
    list.push(fill(
        mesh(&triangles, None, Transform::IDENTITY),
        Transform::IDENTITY,
    ));
    assert_eq!(regions(&list), [Construct::Shading]);
}

/// A mesh whose alpha varies cannot cross as one `Opacity`, as a ramp's cannot.
#[test]
fn a_mesh_whose_alpha_varies_is_a_named_region() {
    let triangles = split(
        (20.0, 10.0, 180.0, 90.0),
        [
            Color::rgba(0.2, 0.2, 0.2, 1.0),
            Color::rgba(0.2, 0.2, 0.2, 0.5),
            Color::rgba(0.2, 0.2, 0.2, 1.0),
            Color::rgba(0.2, 0.2, 0.2, 1.0),
        ],
        Corners::Colours,
    );
    let mut list = page();
    list.push(fill(
        mesh(&triangles, None, Transform::IDENTITY),
        Transform::IDENTITY,
    ));
    assert_eq!(regions(&list), [Construct::Shading]);
}

/// §8.7.4.5.7's patch, flat and parametric: tessellated at the job's pixels as the oracle
/// tessellates it (ADR 4703), each triangle then a linear brush exactly.
#[test]
fn a_parametric_patch_is_tessellated_where_the_oracle_tessellates_it() {
    let (x0, y0, width, height) = (30.0_f32, 15.0_f32, 140.0_f32, 70.0_f32);
    #[expect(clippy::cast_precision_loss, reason = "indices below 4")]
    let net: [[Point; 4]; 4] = std::array::from_fn(|row| {
        std::array::from_fn(|column| {
            Point::new(
                x0 + width * column as f32 / 3.0,
                y0 + height * row as f32 / 3.0,
            )
        })
    });
    let patches = PatchMesh {
        patches: [SurfacePatch {
            net,
            corners: PatchCorners::Parameters([0.0, 0.25, 1.0, 0.5]),
        }]
        .into(),
        smoothness: 0.01,
    };
    let mut list = page();
    list.push(fill(
        Paint::Shading(Arc::new(Shading {
            kind: Arc::new(ShadingKind::Mesh {
                triangles: Arc::new([]),
                patches: Some(patches),
                ramp: Some(three(1.0)),
            }),
            transform: Transform::IDENTITY,
            background: None,
            anti_alias: false,
        })),
        Transform::IDENTITY,
    ));
    exact(&list);
}
