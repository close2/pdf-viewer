//! Where the close is, and where it is called: read off the sources (ADRs 1945, 3361).
//!
//! [`inherited_descriptors::keep_only_the_standard_descriptors`] is a safe function whose soundness
//! rests on a position — `main`'s first statement, before anything owns a descriptor past the
//! three — which no type can state. So this file states it, as `viewer-qt`'s `unsafe_position.rs`
//! states its own crate's position: the crate lifts the denial twice, on the first statement's
//! close and on [`inherited_descriptors::give_back`]'s, each `unsafe` the one call; every source in
//! the tree that names the crate is a helper program whose root forbids `unsafe` and whose `main`
//! calls it first, or one of [`MAPPERS`], which map shared memory or give a decoder's descriptor
//! back; and the ring's mapping lifts it twice, once for each side's copy (ADR 3515).
//!
//! What the close *does* is asked of a running worker by `pdf-sandbox`'s
//! `tests/inherited_descriptors.rs`.

#![forbid(unsafe_code)]

use std::path::{Path, PathBuf};

/// The helpers that close what they inherited, each started with exactly standard input, output and
/// error: the image decoder, the confined viewer, the script engine, the media decoder, the sound
/// helper, the transform suite's worker and the document-as-a-directory generator (ADR 3378).
const CALLERS: [&str; 7] = [
    "pdf-media-worker/src/bin/pdf-media-worker.rs",
    "pdf-sandbox/src/bin/pdf-sandbox-worker.rs",
    "pdf-script-worker/src/bin/pdf-script-worker.rs",
    "pdf-vfs/src/bin/pdf-vfs-worker.rs",
    "quorra-sound/src/bin/quorra-sound.rs",
    "quorra-transform/src/bin/quorra-transform-worker.rs",
    "viewer-confined/src/bin/pdf-view-worker.rs",
];

/// The sources that map shared memory: the transport's ring (ADRs 3513, 3515), and the decoder's
/// raster region, made and read by the parent's `region.rs`, written by the worker's loop through
/// the protocol's encoder (ADR 4304).
const MAPPERS: [&str; 4] = [
    "confined-transport/src/ring.rs",
    "pdf-sandbox/src/protocol.rs",
    "pdf-sandbox/src/region.rs",
    "pdf-sandbox/src/worker.rs",
];

/// The tree's crates directory.
fn crates() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

/// A line with its comment removed and the lint's own name taken out, so that only a use of the
/// permission is left to find: the attributes that name `unsafe_code` state the rule.
fn code_only(line: &str) -> String {
    let code = line.find("//").map_or(line, |at| &line[..at]);
    code.replace("unsafe_code", "")
}

/// Every Rust source under a crate's `src/`, as a path relative to the crates directory.
fn sources() -> Vec<String> {
    let root = crates();
    let mut found = Vec::new();
    // An unreadable directory finds no caller, which the assertion on `CALLERS` then fails.
    let Ok(entries) = std::fs::read_dir(&root) else {
        return found;
    };
    for entry in entries.flatten() {
        let mut stack = vec![entry.path().join("src")];
        while let Some(path) = stack.pop() {
            if path.is_dir() {
                let Ok(inner) = std::fs::read_dir(&path) else {
                    continue;
                };
                stack.extend(inner.flatten().map(|one| one.path()));
            } else if path.extension().is_some_and(|extension| extension == "rs")
                && let Ok(relative) = path.strip_prefix(&root)
            {
                found.push(relative.to_string_lossy().into_owned());
            }
        }
    }
    found.sort();
    found
}

#[test]
fn the_crate_lifts_the_denial_twice_and_each_unsafe_is_a_close() {
    let path = crates().join("inherited-descriptors/src/lib.rs");
    let source = std::fs::read_to_string(&path).expect("the crate's root");
    assert_eq!(
        source.matches("#![deny(unsafe_code)]").count(),
        1,
        "the root denies it"
    );
    let lines: Vec<&str> = source.lines().collect();
    let lifts: Vec<usize> = lines
        .iter()
        .enumerate()
        .filter(|(at, line)| {
            line.trim() == "#[expect("
                && lines
                    .get(at.saturating_add(1))
                    .is_some_and(|next| next.trim() == "unsafe_code,")
        })
        .map(|(at, _)| at)
        .collect();
    let lifted: Vec<&str> = lifts
        .iter()
        .filter_map(|lift| {
            lines
                .iter()
                .skip(lift.saturating_add(1))
                .map(|line| line.trim())
                .find(|line| line.starts_with("pub fn "))
        })
        .collect();
    assert_eq!(
        lifted,
        vec![
            "pub fn keep_only_the_standard_descriptors() -> std::io::Result<()> {",
            "pub fn give_back(descriptor: std::os::fd::OwnedFd) -> std::io::Result<()> {",
        ],
        "the denial is lifted on the two closes and nowhere else (ADRs 1945, 4304)"
    );
    let uses: Vec<String> = lines
        .iter()
        .map(|line| code_only(line))
        .filter(|line| line.contains("unsafe"))
        .map(|line| line.trim().to_owned())
        .collect();
    assert_eq!(
        uses,
        vec![
            "let closed = unsafe { libc::close_range(3, u32::MAX, 0) };".to_owned(),
            "if unsafe { libc::close(number) } == 0 {".to_owned(),
        ],
        "each `unsafe` is its one call"
    );
}

#[test]
fn every_caller_is_a_helper_whose_main_calls_it_first() {
    let root = crates();
    let naming: Vec<String> = sources()
        .into_iter()
        .filter(|path| !path.starts_with("inherited-descriptors/"))
        .filter(|path| {
            std::fs::read_to_string(root.join(path))
                .is_ok_and(|text| text.contains("inherited_descriptors"))
        })
        .collect();
    let mut expected: Vec<&str> = CALLERS.iter().chain(MAPPERS.iter()).copied().collect();
    expected.sort_unstable();
    assert_eq!(
        naming, expected,
        "the sources that name the crate are the seven helpers' programs and the sources that map \
         shared memory, and a new caller is a new helper to name here (ADRs 3361, 3515, 4304)"
    );
    for path in MAPPERS {
        let source = std::fs::read_to_string(root.join(path))
            .unwrap_or_else(|error| panic!("{path} maps the ring: {error}"));
        assert!(
            source.contains("inherited_descriptors::shared_mapping")
                && !source.contains("keep_only_the_standard_descriptors"),
            "{path}: it maps shared memory and never closes by number"
        );
    }
    for path in CALLERS {
        let source = std::fs::read_to_string(root.join(path))
            .unwrap_or_else(|error| panic!("{path} is a helper: {error}"));
        assert_eq!(
            source.matches("#![forbid(unsafe_code)]").count(),
            1,
            "{path}: the program forbids `unsafe`, because the close is not its own"
        );
        assert_eq!(
            source.matches("inherited_descriptors::").count(),
            1,
            "{path}: it calls the close once"
        );
        let first = source
            .lines()
            .skip_while(|line| !line.starts_with("fn main()"))
            .nth(1)
            .map(str::trim);
        assert_eq!(
            first,
            Some(
                "if let Err(error) = inherited_descriptors::keep_only_the_standard_descriptors() {"
            ),
            "{path}: and the call is `main`'s first statement"
        );
    }
}

#[test]
fn the_mapping_lifts_the_denial_twice_each_on_one_copy() {
    let path = crates().join("inherited-descriptors/src/shared_mapping.rs");
    let source = std::fs::read_to_string(&path).expect("the mapping's module");
    let lines: Vec<&str> = source.lines().collect();
    let lifted: Vec<&str> = lines
        .iter()
        .enumerate()
        .filter(|(at, line)| {
            line.trim() == "#[expect("
                && lines
                    .get(at.saturating_add(1))
                    .is_some_and(|next| next.trim() == "unsafe_code,")
        })
        .filter_map(|(at, _)| {
            lines
                .iter()
                .skip(at.saturating_add(1))
                .map(|line| line.trim())
                .find(|line| line.starts_with("pub fn "))
        })
        .collect();
    assert_eq!(
        lifted,
        vec![
            "pub fn copy_out(&self, offset: usize, into: &mut [u8]) -> bool {",
            "pub fn region_mut(&mut self, offset: usize, length: usize) -> Option<&mut [u8]> {",
        ],
        "the host's copy out and the worker's slot are the two lifts (ADR 3515)"
    );
    let uses: Vec<String> = lines
        .iter()
        .map(|line| code_only(line))
        .filter(|line| line.contains("unsafe"))
        .map(|line| line.trim().to_owned())
        .collect();
    assert_eq!(
        uses,
        vec![
            "unsafe {".to_owned(),
            "Some(unsafe { std::slice::from_raw_parts_mut(self.map.as_mut_ptr().add(offset), length) })"
                .to_owned(),
        ],
        "and each has one `unsafe`"
    );
}
