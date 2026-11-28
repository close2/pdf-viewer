//! A render plan's pages never stack on one another's stack (review 2317's C01, ADR 3941).
//!
//! `pdf_model`'s `MAX_FORM_DEPTH` is a bound on stack argued for *one* interpretation, and the
//! rasterisation after it, on a thread of 2 MiB. A rayon thread that waits on a nested region —
//! a JPEG decode here, which runs the pool's queued jobs while its bands are decoded — runs any queued job on top of the waiting frame, so a page drawn as
//! one item of a pool's `par_iter` could find the next page's whole interpretation stacked above
//! its own. These tests draw sixty-four pages, each a chain of sixty forms ending in a transparency
//! group that draws a JPEG, on a pool of two threads, and look at the stack two ways:
//!
//! - **the stack every page's output was opened from**: a sink records the address of one of its
//!   own locals with the thread it ran on. Pages drawn one after another on a thread open their
//!   outputs from the same frame; a page drawn on top of another opens it a whole page deeper.
//! - **an abort**: the same sixty-four pages twenty times over at the 2 MiB a pool thread is given,
//!   in a child process, because a stack overflow is not a panic a test can catch.
//!
//! Nothing here is a measurement of a renderer: the expected values are the depth argument's own.

#![expect(
    clippy::arithmetic_side_effects,
    reason = "test code: object numbers and offsets of a fixture of a few thousand objects, and \
              distances between two addresses on one stack"
)]
#![expect(
    clippy::expect_used,
    reason = "test code: a fixture that cannot be built or a child that cannot be started has found \
              no defect in the pool"
)]

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::io::Write;
use std::process::Command;
use std::sync::Mutex;

use pdf_transform::render::{ImageFormat, RenderPlan, Sizing};
use pdf_transform::{Budget, Exit, Plan, Policy, Sinks, Source, apply};

/// The pages, as many as `render-cpu` and the plan's split give a two-thread pool many to queue.
const PAGES: usize = 64;
/// The forms each page nests, below `MAX_FORM_DEPTH`'s sixty-four.
const DEPTH: usize = 60;
/// The variable that makes this binary the child, naming the pool's stack and the repetitions.
const CHILD: &str = "PDF_TRANSFORM_NESTED_POOLS_CHILD";
/// What the child prints before the widest spread it saw on one thread.
const SPREAD: &str = "spread:";
/// How far apart two pages' outputs may be opened on one thread and still be one page after
/// another: the frames of a loop's iteration are the same frames every time, so the honest value
/// is nought, and this allows for nothing like a page's interpretation between them.
const ONE_FRAME: usize = 4 << 10;

/// A JPEG the pages draw, 48 by 200 samples of grey: what makes a pool thread run other work
/// while it waits, because `pdf_model`'s DCT decode hands its bands to the pool and, from one of
/// the pool's own threads, runs the pool's queued jobs until they are done.
const PICTURE: &[u8] = include_bytes!("../../pdf-model/tests/restart/grey_row.jpg");

/// Sixty-four pages, each a chain of [`DEPTH`] forms of its own whose last is a transparency
/// group drawing a JPEG of its own — so that no page's decode is another page's cached answer.
fn deep_pages() -> Vec<u8> {
    let mut objects: Vec<Vec<u8>> = Vec::new();
    // 1 the catalog, 2 the page tree; then per page: the page, its content, its forms, its image.
    let per_page = 3 + DEPTH;
    let page_number = |at: usize| 3 + at * per_page;
    objects.push(b"<< /Type /Catalog /Pages 2 0 R >>".to_vec());
    let kids = (0..PAGES).fold(String::new(), |mut kids, at| {
        let _ = write!(kids, "{} 0 R ", page_number(at));
        kids
    });
    objects.push(format!("<< /Type /Pages /Kids [{kids}] /Count {PAGES} >>").into_bytes());
    for at in 0..PAGES {
        let page = page_number(at);
        let first_form = page + 2;
        let image = first_form + DEPTH;
        objects.push(
            format!(
                "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 600 600] \
                 /Resources << /XObject << /F {first_form} 0 R >> >> /Contents {} 0 R >>",
                page + 1
            )
            .into_bytes(),
        );
        let drawing = "q 1 0 0 1 0 0 cm /F Do Q";
        objects.push(
            format!(
                "<< /Length {} >>\nstream\n{drawing}\nendstream",
                drawing.len() + 1
            )
            .into_bytes(),
        );
        for level in 0..DEPTH {
            let (group, marks, next) = if level + 1 == DEPTH {
                (
                    "/Group << /S /Transparency /I true >>",
                    "0 0.5 1 rg 10 10 580 580 re f q 580 0 0 580 10 10 cm /I Do Q",
                    format!("/I {image} 0 R"),
                )
            } else {
                (
                    "",
                    "0.5 g 0 0 600 600 re f /F Do",
                    format!("/F {} 0 R", first_form + level + 1),
                )
            };
            objects.push(
                format!(
                    "<< /Type /XObject /Subtype /Form /BBox [0 0 600 600] {group} \
                     /Resources << /XObject << {next} >> >> /Length {} >>\nstream\n{marks}\n\
                     endstream",
                    marks.len() + 1
                )
                .into_bytes(),
            );
        }
        let mut picture = format!(
            "<< /Type /XObject /Subtype /Image /Width 48 /Height 200 /ColorSpace /DeviceGray \
             /BitsPerComponent 8 /Filter /DCTDecode /Length {} >>\nstream\n",
            PICTURE.len()
        )
        .into_bytes();
        picture.extend_from_slice(PICTURE);
        picture.extend_from_slice(b"\nendstream");
        objects.push(picture);
    }
    let mut bytes = b"%PDF-1.7\n".to_vec();
    let mut offsets = Vec::new();
    for (at, object) in objects.iter().enumerate() {
        offsets.push(bytes.len());
        bytes.extend_from_slice(format!("{} 0 obj\n", at + 1).as_bytes());
        bytes.extend_from_slice(object);
        bytes.extend_from_slice(b"\nendobj\n");
    }
    let xref = bytes.len();
    let size = objects.len() + 1;
    let mut table = format!("xref\n0 {size}\n0000000000 65535 f \n");
    for offset in offsets {
        let _ = writeln!(table, "{offset:010} 00000 n ");
    }
    let _ = write!(
        table,
        "trailer\n<< /Size {size} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n"
    );
    bytes.extend_from_slice(table.as_bytes());
    bytes
}

/// Sinks that keep no bytes and note where on which thread each output was opened.
#[derive(Default)]
struct WhereOpened {
    opened: Mutex<Vec<(std::thread::ThreadId, usize)>>,
}

impl Sinks for WhereOpened {
    fn open(&self, _name: &str) -> std::io::Result<Box<dyn Write + Send + '_>> {
        let here = 0_u8;
        let address = std::hint::black_box(&raw const here).addr();
        self.opened
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .push((std::thread::current().id(), address));
        Ok(Box::new(std::io::sink()))
    }
}

impl WhereOpened {
    /// The widest distance between two outputs opened on one thread, in bytes.
    fn widest_spread(&self) -> usize {
        let mut by_thread: BTreeMap<String, (usize, usize)> = BTreeMap::new();
        for &(thread, address) in self
            .opened
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .iter()
        {
            let range = by_thread
                .entry(format!("{thread:?}"))
                .or_insert((address, address));
            range.0 = range.0.min(address);
            range.1 = range.1.max(address);
        }
        by_thread
            .values()
            .map(|(low, high)| high - low)
            .max()
            .unwrap_or(0)
    }
}

/// The child's work: the pages on a two-thread global pool of `stack` bytes, `rounds` times.
fn draw_in_this_process(stack: usize, rounds: usize) {
    rayon::ThreadPoolBuilder::new()
        .num_threads(2)
        .stack_size(stack)
        .build_global()
        .expect("the child builds the global pool once");
    let bytes = deep_pages();
    let plan = Plan::Render(RenderPlan {
        source: 0,
        pages: "1-end".parse().expect("every page"),
        size: Sizing::Dpi(72.0),
        format: ImageFormat::Png,
        page_box: None,
        annotations: true,
        names: "page-%d.png".parse().expect("a pattern"),
        strips: Some(render_cpu::MAX_STRIPS),
    });
    let mut widest = 0;
    for _ in 0..rounds {
        let sinks = WhereOpened::default();
        let report = apply(
            &plan,
            &[Source::new(bytes.clone())],
            &sinks,
            &Policy::default(),
            &Budget::default(),
        )
        .expect("the render plan applies");
        assert_eq!(report.exit(false, false), Exit::Success, "{report:?}");
        assert_eq!(report.outputs.len(), PAGES);
        widest = widest.max(sinks.widest_spread());
    }
    println!("{SPREAD}{widest}");
}

/// Runs `test` again in a child process as the child, and returns its exit and standard output.
fn child(test: &str, stack: usize, rounds: usize) -> (std::process::ExitStatus, String) {
    let output = Command::new(std::env::current_exe().expect("this test binary"))
        .args([test, "--exact", "--nocapture", "--test-threads=1"])
        .env(CHILD, format!("{stack},{rounds}"))
        .output()
        .expect("the child starts");
    (
        output.status,
        String::from_utf8_lossy(&output.stdout).into_owned(),
    )
}

/// The child's half of either test, where this process is the child; `false` where it is not.
fn as_child() -> bool {
    let Ok(asked) = std::env::var(CHILD) else {
        return false;
    };
    let (stack, rounds) = asked.split_once(',').expect("stack,rounds");
    draw_in_this_process(
        stack.parse().expect("a stack size"),
        rounds.parse().expect("a count"),
    );
    true
}

/// Every page's output is opened from the frame the one before it was opened from, on a stack
/// large enough that a page stacked on another could not abort: one page at a time per stack.
#[test]
fn no_page_is_drawn_on_top_of_another() {
    if as_child() {
        return;
    }
    let (status, said) = child("no_page_is_drawn_on_top_of_another", 256 << 20, 3);
    assert!(status.success(), "{status}: {said}");
    let spread: usize = said
        .lines()
        .find_map(|line| line.split_once(SPREAD).map(|(_, spread)| spread))
        .expect("the child says its spread")
        .trim()
        .parse()
        .expect("a number");
    assert!(
        spread < ONE_FRAME,
        "two outputs on one thread were opened {spread} bytes apart: a page was drawn on top of \
         another"
    );
}

/// The sixty-four pages, twenty times, on a two-thread pool of the 2 MiB `MAX_FORM_DEPTH`'s
/// argument counts on, end without the stack overflowing.
#[test]
fn deep_pages_on_a_small_pool_do_not_overflow() {
    if as_child() {
        return;
    }
    let (status, said) = child("deep_pages_on_a_small_pool_do_not_overflow", 2 << 20, 20);
    assert!(status.success(), "{status}: {said}");
}
