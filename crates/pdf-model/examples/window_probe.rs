//! Whether a window of a page is the page's pixels there, and which commands make it not.
//!
//! ISO 32000-2 §10.7.4: "Pixel boundaries always fall on integer coordinates in device space",
//! so a window of a page whose corner is a whole number of the page's pixels owes, pixel for
//! pixel, what the page drawn whole has there (ADR 2132). `render-cpu`'s
//! `tests/all/window_on_the_page_grid.rs` holds that for constructed marks; this holds it for a
//! document's page, and where the two differ it bisects the page's display list to the
//! top-level commands that alone still differ, so that the construction can be read.
//!
//! `cargo run -p pdf-model --example window_probe -- <file.pdf> <page> <scale> <left> <top>
//! <width> <height> [--against LEFT,TOP,WIDTH,HEIGHT] [--keep FROM..TO] [--bisect]`
//!
//! `--against` compares with a wider window holding this one rather than with the page drawn
//! whole: the same claim, since both owe the page's pixels, at the cost of two windows rather than
//! a page — what makes bisecting a page of half a million commands affordable.
//!
//! `--keep` draws only top-level commands `FROM..TO`; `--bisect` first finds the shortest prefix
//! that differs and then the latest start that still does, each by halving. The bisection assumes
//! that a difference, once present, stays — a later command painting it over breaks that, and the
//! printed counts at each step are there to show it.

#![expect(
    clippy::print_stdout,
    clippy::expect_used,
    clippy::arithmetic_side_effects,
    clippy::too_many_lines,
    reason = "a diagnostic binary: its output is the point, a bad argument or an unopenable file \
              should stop it loudly rather than be handled, its arithmetic is over indices and \
              pixels it was given, and its one function reads as the steps it prints"
)]

use std::ops::Range;

use pdf_render::{DisplayList, Raster, TargetSpec};
use render_cpu::{CpuRasterizer, Shown};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let number = |at: usize| -> f64 { args[at].parse().expect("a number") };
    let path = &args[0];
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a page number and pixel coordinates typed by a person"
    )]
    let (page, left, top, width, height) = (
        number(1) as usize,
        number(3) as u32,
        number(4) as u32,
        number(5) as u32,
        number(6) as u32,
    );
    #[expect(clippy::cast_possible_truncation, reason = "a scale typed by a person")]
    let scale = number(2) as f32;
    let flag = |name: &str| args.iter().position(|word| word == name);
    let document =
        pdf_syntax::Document::open(std::fs::read(path).expect("readable")).expect("a PDF");
    let pages = pdf_model::Pages::new(&document);
    let page = pages.get(page.saturating_sub(1)).expect("that page");
    let view = pdf_model::view::ViewState::of(&document);
    let list = pdf_model::content::interpret_with(&document, &page, &view).display_list;
    let target = TargetSpec::for_page(&list, scale, 1 << 34).expect("a target");
    let window = Shown {
        left,
        top,
        width,
        height,
    };
    let count = list.commands().len();
    println!(
        "page {}x{}, window {left},{top} {width}x{height}, {count} top-level commands",
        target.width, target.height
    );
    let against = flag("--against").map(|at| {
        let parts: Vec<u32> = args[at + 1]
            .split(',')
            .map(|part| part.parse().expect("a number"))
            .collect();
        Shown {
            left: parts[0],
            top: parts[1],
            width: parts[2],
            height: parts[3],
        }
    });
    let range = flag("--keep").map_or(0..count, |at| {
        let (from, to) = args[at + 1].split_once("..").expect("FROM..TO");
        from.parse().expect("a number")..to.parse().expect("a number")
    });
    if let Some(at) = flag("--only") {
        let chosen: Vec<usize> = args[at + 1]
            .split(',')
            .map(|index| index.parse().expect("a number"))
            .collect();
        let found = differing(&kept(&list, &chosen), target, window, against);
        println!("commands {chosen:?}: {} pixels differ", found.len());
        describe(&list, &chosen);
        return;
    }
    let found = differing(
        &kept(&list, &indices(range.clone())),
        target,
        window,
        against,
    );
    report(&range, &found);
    if flag("--bisect").is_none() || found.is_empty() {
        return;
    }
    let differs_among = |chosen: &[usize]| {
        let found = differing(&kept(&list, chosen), target, window, against);
        println!(
            "{} commands kept: {} pixels differ",
            chosen.len(),
            found.len()
        );
        !found.is_empty()
    };
    let differs = |range: Range<usize>| {
        let found = differing(
            &kept(&list, &indices(range.clone())),
            target,
            window,
            against,
        );
        report(&range, &found);
        !found.is_empty()
    };
    // The shortest prefix of `range` that differs: `end` differs, `below` does not.
    let (mut below, mut end) = (range.start, range.end);
    while end - below > 1 {
        let middle = below + (end - below) / 2;
        if differs(range.start..middle) {
            end = middle;
        } else {
            below = middle;
        }
    }
    // The latest start that still differs with that end.
    let (mut start, mut above) = (range.start, end);
    while above - start > 1 {
        let middle = start + (above - start) / 2;
        if differs(middle..end) {
            start = middle;
        } else {
            above = middle;
        }
    }
    println!("smallest run found: {start}..{end}");
    // Then every command of the run that the difference does not need, dropped a chunk at a
    // time, halving the chunk when no chunk of its size can go.
    let mut chosen = indices(start..end);
    let mut chunk = chosen.len() / 2;
    while chunk >= 1 {
        let mut at = 0;
        let mut dropped = false;
        while at < chosen.len() {
            let without: Vec<usize> = chosen
                .iter()
                .enumerate()
                .filter(|(position, _)| *position < at || *position >= at + chunk)
                .map(|(_, index)| *index)
                .collect();
            if !without.is_empty() && differs_among(&without) {
                chosen = without;
                dropped = true;
            } else {
                at += chunk;
            }
        }
        if !dropped {
            chunk /= 2;
        }
    }
    println!("commands the difference needs: {chosen:?}");
    let found = differing(&kept(&list, &chosen), target, window, against);
    report(&(0..0), &found);
    describe(&list, &chosen);
}

/// Each of `chosen` printed, with the clip chain it is drawn under.
fn describe(list: &DisplayList, chosen: &[usize]) {
    for &index in chosen {
        let command = &list.commands()[index];
        let text = format!("{command:?}");
        let shown: String = text.chars().take(3000).collect();
        println!("command {index}: {shown}");
        let mut at = command.clip();
        while let Some(id) = at {
            let clip = list.clip(id).expect("a clip of this list");
            let text = format!("{:?} {:?} {:?}", clip.path, clip.transform, clip.fill_rule);
            let shown: String = text.chars().take(1500).collect();
            println!("  under {id:?}: {shown}");
            at = clip.parent;
        }
    }
}

/// The indices `range` covers.
fn indices(range: Range<usize>) -> Vec<usize> {
    range.collect()
}

/// `list` with only its top-level commands `chosen`, every table kept so identifiers still
/// resolve — and the same commands of a four-component page's black list, whose geometry is the
/// chromatic list's command for command (`DisplayList::set_blending`), so the halves stay a page.
fn kept(list: &DisplayList, chosen: &[usize]) -> DisplayList {
    let only = |list: &DisplayList| {
        let mut kept = list.clone();
        let taken = kept.split_off_commands(0);
        kept.put_back(chosen.iter().map(|index| taken[*index].clone()).collect());
        kept
    };
    let mut kept = only(list);
    if let (Some(space), Some(black)) = (list.blending(), list.black()) {
        kept.set_blending(space.clone(), only(black));
    }
    kept
}

/// The pixels of `window` drawn as a window that are not the page's drawn whole: column and row
/// on the page, and the two pixels.
fn differing(
    list: &DisplayList,
    target: TargetSpec,
    window: Shown,
    against: Option<Shown>,
) -> Vec<(u32, u32, [u8; 4], [u8; 4])> {
    let reference = against.unwrap_or(Shown {
        left: 0,
        top: 0,
        width: target.width,
        height: target.height,
    });
    let whole = CpuRasterizer::new()
        .rasterize_window(list, target, reference)
        .expect("the reference drawn");
    let part = CpuRasterizer::new()
        .rasterize_window(list, target, window)
        .expect("drawn as a window");
    let pixel = |raster: &Raster, x: u32, y: u32| -> [u8; 4] {
        let at = ((y * raster.width + x) * 4) as usize;
        raster.data[at..at + 4].try_into().expect("four bytes")
    };
    let mut found = Vec::new();
    for y in 0..window.height {
        for x in 0..window.width {
            let (page, shown) = (
                pixel(
                    &whole,
                    window.left + x - reference.left,
                    window.top + y - reference.top,
                ),
                pixel(&part, x, y),
            );
            if page != shown {
                found.push((window.left + x, window.top + y, page, shown));
            }
        }
    }
    found
}

/// One line for a range, and the first pixels that differ.
fn report(range: &Range<usize>, found: &[(u32, u32, [u8; 4], [u8; 4])]) {
    println!("commands {range:?}: {} pixels differ", found.len());
    for (x, y, page, shown) in found.iter().take(8) {
        println!("  ({x}, {y}): page {page:?}, window {shown:?}");
    }
}
