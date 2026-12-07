//! §8.7.4.5.2's function-based shading printed as the oracle's region (ADRs 4701 and 4847), read
//! back within `check`'s one level, its pixels at named points the function's own value there.
//!
//! The expected values follow from the clause — "the colour at every point in the domain is
//! defined by a specified mathematical function" — evaluated at the pixel's centre carried back
//! through `/Matrix` into the domain.
#![expect(
    clippy::expect_used,
    reason = "test code: a fixture that does not write must fail loudly"
)]

use std::sync::Arc;

use pdf_render::paint::{BlendMode, Color, Paint};
use pdf_render::{
    ColourGrid, ColoursAtDeviceScale, Command, DeferredColours, DisplayList, FillRule, Patch, Path,
    PathCommand, Point, Rasterizer as _, Rect, Shading, ShadingKind, Size, TargetSpec, Transform,
};
use print_job::check;
use print_job::ticket::Ticket;
use print_job::xps::{self, Construct, Limits, PageToWrite, Written};

/// A function of the unit square, evaluated at each cell's centre of whatever grid is asked for,
/// as a file's `/Function` is by `pdf-model`'s producer.
#[derive(Debug)]
struct Function(fn(f32, f32) -> [f32; 3]);

impl ColoursAtDeviceScale for Function {
    fn colours(&self, patch: Patch) -> ColourGrid {
        let (width, height) = (patch.grid.width, patch.grid.height);
        #[expect(clippy::cast_precision_loss, reason = "grid sides are device pixels")]
        let pixels = (0..height)
            .flat_map(|row| (0..width).map(move |column| (column, row)))
            .map(|(column, row)| {
                let across = (column as f32 + 0.5) / width as f32;
                let down = (row as f32 + 0.5) / height as f32;
                let [r, g, b] = (self.0)(across, down);
                Color::rgb(r, g, b)
            })
            .collect();
        ColourGrid {
            width,
            height,
            pixels,
            covers: [0.0, 1.0, 0.0, 1.0],
        }
    }

    fn is_opaque(&self) -> bool {
        true
    }
}

/// The domain's unit square onto the page's `20..180` by `10..90`, as `/Matrix` places it.
const PLACED: Transform = Transform {
    a: 160.0,
    b: 0.0,
    c: 0.0,
    d: 80.0,
    e: 20.0,
    f: 10.0,
};

fn page_with(function: fn(f32, f32) -> [f32; 3]) -> DisplayList {
    let mut list = DisplayList::new(Size::new(200.0, 100.0));
    list.set_content_clip(Rect::from_corners(
        Point::new(0.0, 0.0),
        Point::new(200.0, 100.0),
    ));
    // §8.7.4.5.2's domain is where the shading marks, which the interpreter states as the shape.
    let mut domain = Path::new();
    domain.push(PathCommand::MoveTo(Point::new(20.0, 10.0)));
    domain.push(PathCommand::LineTo(Point::new(180.0, 10.0)));
    domain.push(PathCommand::LineTo(Point::new(180.0, 90.0)));
    domain.push(PathCommand::LineTo(Point::new(20.0, 90.0)));
    domain.push(PathCommand::Close);
    list.push(Command::Fill {
        path: Arc::new(domain),
        transform: Transform::IDENTITY,
        fill_rule: FillRule::NonZero,
        paint: Paint::Shading(Arc::new(Shading {
            kind: Arc::new(ShadingKind::Sampled {
                domain: [0.0, 1.0, 0.0, 1.0],
                source: DeferredColours::new(Arc::new(Function(function))),
                program: None,
            }),
            transform: PLACED,
            background: None,
            anti_alias: false,
        })),
        clip: None,
        mask: None,
        blend: BlendMode::Normal,
    });
    list
}

fn target(list: &DisplayList) -> TargetSpec {
    TargetSpec::for_page(list, 150.0 / 72.0, 1 << 26).expect("a small page has a target")
}

fn written(list: &DisplayList) -> Written {
    xps::write(
        &[PageToWrite {
            list,
            target: target(list),
            glyphs: &[],
            tiled_fills: &[],
            images: &[],
            colours: &[],
        }],
        &Ticket::default(),
        &xps::Options::default(),
    )
    .expect("the job writes")
}

/// A smooth function with a bend in every channel: no single brush states it.
fn smooth(x: f32, y: f32) -> [f32; 3] {
    [x * x, y, 0.2 + 0.6 * x * y]
}

/// A smooth function is the oracle's region, named, and at the centroid, the four quarter points
/// and near each corner of the domain the printed pixel is the function at that pixel's centre.
///
/// The bound at a named point: the oracle's cell held to its nearest level, half a level, read
/// bilinearly between cell centres one device pixel apart, which moves this function by under a
/// thousandth of a level; the raster's rounding, half a level; the region's PNG, nothing — 1.0
/// level and the thousandth.
#[test]
fn a_smooth_function_is_the_oracles_region_at_the_functions_colours() {
    let list = page_with(smooth);
    let written = written(&list);
    let constructs: Vec<Construct> = written
        .fallbacks
        .iter()
        .map(|region| region.construct)
        .collect();
    assert_eq!(constructs, [Construct::Shading]);
    let read = xps::read(&written.package, &Limits::default()).expect("the package reads back");
    let compared = check::read_back(&list, &read[0], target(&list)).expect("both draw");
    assert!(compared.within_bound(), "{compared:?}");
    assert!(compared.keeps_every_mark(), "{compared:?}");

    let spec = target(&list);
    let raster = render_cpu::CpuRasterizer::new()
        .rasterize(&read[0], spec)
        .expect("the read-back draws");
    let to_domain = PLACED
        .then(spec.transform)
        .invert()
        .expect("the placement inverts");
    for (x, y) in [
        (0.5, 0.5),
        (0.25, 0.25),
        (0.75, 0.25),
        (0.25, 0.75),
        (0.75, 0.75),
        (0.03, 0.04),
        (0.97, 0.96),
    ] {
        let device = PLACED.then(spec.transform).apply(Point::new(x, y));
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "a point of the domain, inside the raster"
        )]
        let (column, row) = (device.x.floor() as u32, device.y.floor() as u32);
        let at = usize::try_from((row * raster.width + column) * 4).expect("inside the raster");
        #[expect(clippy::cast_precision_loss, reason = "pixel indices")]
        let centre = to_domain.apply(Point::new(column as f32 + 0.5, row as f32 + 0.5));
        let want = smooth(centre.x, centre.y);
        for k in 0..3 {
            let drawn = f32::from(raster.data[at + k]);
            assert!(
                (drawn - want[k] * 255.0).abs() <= 1.001,
                "at ({x}, {y}): drew {drawn} in channel {k}, §8.7.4.5.2's function gives {}",
                want[k] * 255.0
            );
        }
    }
}

/// A function that changes colour at every cell is the oracle's region, named, as every function
/// is, and read back within the level.
#[test]
fn a_function_finer_than_its_grid_is_a_named_region() {
    fn speckle(x: f32, y: f32) -> [f32; 3] {
        let cell = (x * 977.0).sin() * (y * 613.0).cos();
        [cell.abs(), 1.0 - cell.abs(), 0.5]
    }
    let list = page_with(speckle);
    let written = written(&list);
    let constructs: Vec<Construct> = written
        .fallbacks
        .iter()
        .map(|region| region.construct)
        .collect();
    assert_eq!(constructs, [Construct::Shading]);
    let read = xps::read(&written.package, &Limits::default()).expect("the package reads back");
    let compared = check::read_back(&list, &read[0], target(&list)).expect("both draw");
    assert!(compared.within_bound(), "{compared:?}");
}
