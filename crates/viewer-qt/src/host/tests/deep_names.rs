//! Review 2496's B01 in this host's controls: a page holding a chain of text fields, each `/T` one
//! 64 KiB string (ADR 4762). A field's name joins every ancestor's partial name, so describing every
//! control with its name and its tooltip as text, on every update, made `d²/2` partial names for a
//! chain `d` deep — about 512 GiB for B01's 4096 levels. Each control now says only whether it has a
//! name, and the window asks [`Host::control_name`] for one control's text when it shows it.

#![expect(
    clippy::arithmetic_side_effects,
    reason = "test code: a fixture's numbers are small sums"
)]

use std::io::Write as _;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

use super::{Host, opened};

#[path = "../../../../../tools/conformance/test-support/hostile_shapes.rs"]
mod hostile_shapes;

/// B01's depth.
const LEVELS: usize = 4096;
/// The short chain's depth, opened first: 64 levels written as text are 2016 partial names,
/// 132 MB, a control.
const SHORT: usize = 64;
/// Each level's partial name's length: one 64 KiB `/T`, the same string at every level.
const PARTIAL: usize = 64 << 10;

/// The chain on one page: object 3 the shared partial name, then a text field a level, each the
/// child of the one above and each with one widget, every widget listed in the page's `/Annots`.
fn chain(levels: usize) -> Vec<u8> {
    let first = 5;
    let mut objects = vec![
        format!(
            "<< /Type /Catalog /Pages 2 0 R /AcroForm << /Fields [{first} 0 R] /DA (0 g) >> >>"
        ),
        "<< /Type /Pages /Kids [4 0 R] /Count 1 >>".to_owned(),
        format!("({})", "a".repeat(PARTIAL)),
    ];
    let widgets: Vec<String> = (0..levels)
        .map(|level| format!("{} 0 R", first + 2 * level + 1))
        .collect();
    objects.push(format!(
        "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 400 400] /Annots [{}] >>",
        widgets.join(" ")
    ));
    for level in 0..levels {
        let field = first + 2 * level;
        let parent = if level == 0 {
            String::new()
        } else {
            format!("/Parent {} 0 R", field - 2)
        };
        let kids = if level + 1 == levels {
            format!("[{} 0 R]", field + 1)
        } else {
            format!("[{} 0 R {} 0 R]", field + 2, field + 1)
        };
        objects.push(format!("<< /FT /Tx /T 3 0 R {parent} /Kids {kids} >>"));
        objects.push(format!(
            "<< /Type /Annot /Subtype /Widget /Rect [10 10 100 30] /F 4 /P 4 0 R /Parent {field} 0 R >>"
        ));
    }
    let mut bytes = b"%PDF-1.7\n".to_vec();
    let mut offsets = Vec::with_capacity(objects.len());
    for (index, object) in objects.iter().enumerate() {
        offsets.push(bytes.len());
        write!(bytes, "{} 0 obj\n{object}\nendobj\n", index + 1).expect("write into bytes");
    }
    let xref = bytes.len();
    let size = objects.len() + 1;
    write!(bytes, "xref\n0 {size}\n0000000000 65535 f \n").expect("write xref header");
    for offset in offsets {
        writeln!(bytes, "{offset:010} 00000 n ").expect("write xref entry");
    }
    write!(
        bytes,
        "trailer\n<< /Size {size} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n"
    )
    .expect("write trailer");
    bytes
}

/// A path no other test in this process writes: `cargo test` runs this module's tests as threads
/// of one process, so the process id alone would let one test delete the fixture another is opening.
fn temporary(name: &str) -> PathBuf {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let own = NEXT.fetch_add(1, Ordering::Relaxed);
    std::env::temp_dir().join(format!("pdf-viewer-qt-{name}-{}-{own}", std::process::id()))
}

/// The process's high-water mark, from `/proc`.
fn high_water() -> String {
    std::fs::read_to_string("/proc/self/status")
        .unwrap_or_default()
        .lines()
        .find(|line| line.starts_with("VmHWM"))
        .map_or_default(str::to_owned)
}

/// Opens the chain and describes its controls as the window asks for them on every update.
fn described(levels: usize) -> Host {
    let path = temporary(&format!("deep-names-{levels}.pdf"));
    std::fs::write(&path, chain(levels)).expect("the fixture is written");
    let host = opened(&path);
    let _ = std::fs::remove_file(&path);
    let started = Instant::now();
    let controls = host.controls();
    println!(
        "B01 in Qt, {levels} levels: {} controls described in {:?}, {}",
        controls.len(),
        started.elapsed(),
        high_water()
    );
    assert_eq!(controls.len(), levels, "one control a field");
    assert!(
        controls.iter().all(|control| control.named),
        "every control has a name to show"
    );
    host
}

/// Every control is described with no name written out, the short chain first; one control's
/// tooltip, asked for, is its field's whole name.
#[test]
fn a_deep_chains_controls_are_described_without_their_names_text() {
    for levels in [SHORT, LEVELS] {
        let host = described(levels);
        let bottom = levels - 1;
        assert_eq!(
            host.control_field(bottom)
                .map(pdf_model::view::QualifiedName::len),
            Some(levels * (PARTIAL + 1) - 1),
            "the bottom control is placed for the field joining every level's name"
        );
        assert_eq!(
            host.control_name(0),
            "a".repeat(PARTIAL),
            "the top control's tooltip is its field's name"
        );
    }
}

/// While an assistive technology listens, the window names every control at once (ADR 4926):
/// each name is bounded, so the whole chain's are made in a few mebibytes, where the 64-level
/// chain's written whole are 132 MB.
#[test]
fn a_deep_chains_controls_are_spoken_within_a_bound() {
    for levels in [SHORT, LEVELS] {
        let host = described(levels);
        let started = Instant::now();
        let spoken: usize = (0..levels)
            .map(|index| {
                let name = host.control_spoken(index);
                assert!(
                    name.len() <= viewer_accessibility::NAME_BYTES,
                    "control {index}'s accessible name is {} bytes",
                    name.len()
                );
                name.len()
            })
            .sum();
        println!(
            "B01 in Qt, {levels} levels spoken: {spoken} bytes in {:?}, {}",
            started.elapsed(),
            high_water()
        );
    }
}

/// The process's high-water mark in KiB, from `/proc`.
fn high_water_kib() -> usize {
    high_water()
        .split_whitespace()
        .nth(1)
        .and_then(|kib| kib.parse().ok())
        .unwrap_or_default()
}

/// A person types into the bottom control of B01's chain, commits it, abandons it and drops its
/// list down, and every command the window sends names the field by the field tree's link (ADR
/// 4933): the window's high-water mark rises by less than 64 MiB, where one name written out is
/// 256 MiB. Run alone in a child, whose high-water mark is this test's (review 2498's harness C8).
#[test]
fn a_deep_chains_bottom_control_sends_its_link() {
    // The high-water mark below is the claim: the bottom field's name as text is 256 MiB, past it at
    // once. Processor time is only a guard against a hang, since a loaded machine stretches it (ADR
    // 4990).
    let bounds = hostile_shapes::Bounds::new(std::time::Duration::from_secs(30), usize::MAX);
    let outcome = hostile_shapes::in_a_child(bounds, || {
        let mut host = described(LEVELS);
        let before = high_water_kib();
        let bottom = LEVELS - 1;
        let mut typed = String::new();
        for _ in 0..8 {
            typed.push('w');
            host.set_control(bottom, &typed);
        }
        host.commit_control(bottom, true);
        host.cancel_control(bottom);
        host.opening_list(bottom);
        host.opened_list(bottom);
        let risen = high_water_kib().saturating_sub(before);
        println!("B01 in Qt, the bottom control's commands raised the high-water mark {risen} KiB");
        assert!(
            risen < 64 << 10,
            "the commands for the bottom control raised the high-water mark {risen} KiB"
        );
    });
    println!(
        "B01 in Qt, the bottom control's commands: {:?}",
        outcome.processor
    );
    outcome.assert_within_bounds();
}
