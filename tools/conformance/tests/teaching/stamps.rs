//! Check 8: a walk's stage is re-read whole whenever a file it depends on changes (ADR 5966).
//!
//! The checks above hold *names* true; none reads a sentence, and the *Keeping this document true*
//! section each walk ends with is a duty nothing held, so the walks drifted from the code they teach
//! (review 2321's W57, measured again by review 2398). The owner's answer to Q2193 (A2193) sets the
//! duty and its shape: a stamp per walk, holding the content hash of every file a stage depends on
//! as it stood when that stage was last re-read, written only after the walk's own re-read (review
//! 2321's G3–G8) lands, so the drift already there is never certified as read; and a change to a
//! file a walk depends on fails until **the whole stage naming that file** is re-read and stamped
//! again, because review 2398 found a re-read scoped to a diff keeping two sentences earlier ADRs
//! had made false.
//!
//! - **What a stage depends on** is what its *Maintenance note* says it depends on: every path the
//!   note's paragraph names, read with check 1's own rule for what a path is. The walk declares
//!   its dependencies already, in prose a reader sees, and the stamp reads that declaration rather
//!   than keeping a second list that could disagree with it. A `##` section that has a note is a
//!   stage, and *The whole walk* is one too.
//! - **Where the stamp lives** is [`STAMPS`], one line per walk, stage and file, sorted, so that a
//!   diff of it names exactly which stage a round said it re-read.
//! - **What it hashes** is the file's bytes with every carriage return before a line feed taken
//!   out, so a checkout that writes Windows line endings stamps what a Unix one does; a directory
//!   is its files', in path order. The digest is FNV-1a over 64 bits ([`content_hash`]): this crate
//!   takes no dependency a checker could stop running for, and the question a stamp asks is
//!   whether a file changed by neglect, which 64 bits answer, not whether somebody forged one.
//! - **A walk not yet re-read is in [`UNSTAMPED`]**, with the fix group that owes its re-read, and
//!   holds no stamp. Taking it out of that list is the act of certifying it, and it is refused
//!   until every stage of the walk is stamped.
//!
//! A stamp is written by the same test, never by hand:
//!
//! ```text
//! TEACHING_STAMP='how-a-page-lands-on-the-screen.md#Stage 3' \
//!     cargo test -p conformance --test teaching -- every_stamped_stage_was_read_after_its_files_last_changed
//! ```
//!
//! which re-reads the hashes of that one stage's files and rewrites its lines; naming the walk
//! without `#` stamps every stage of it, which is what a G3–G8 re-read does once it has landed.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use super::{WALKS, claims_a_path, located, read, repository_root, words};

/// The committed stamps, relative to the repository root.
pub(crate) const STAMPS: &str = "doc/teaching/stamps.tsv";

/// The environment variable that names the walk, or the walk and stage, to stamp.
const STAMP_VARIABLE: &str = "TEACHING_STAMP";

/// The walks whose re-read has not landed, each with the fix group of review 2321 that owes it
/// (review 2398's H-groups restate them). They hold no stamp: a stamp taken before the re-read
/// would certify the drift those reviews measured as read (A2193).
pub(crate) const UNSTAMPED: [(&str, &str); 6] = [
    (
        "doc/teaching/how-a-page-lands-on-the-screen.md",
        "review 2321's G3-page",
    ),
    (
        "doc/teaching/how-a-document-becomes-pdfa.md",
        "review 2321's G4-pdfa",
    ),
    (
        "doc/teaching/how-text-is-selected-and-copied.md",
        "review 2321's G5-text",
    ),
    (
        "doc/teaching/how-a-glyph-reaches-the-screen.md",
        "review 2321's G6-glyph",
    ),
    (
        "doc/teaching/how-a-form-field-is-filled.md",
        "review 2321's G7-form",
    ),
    (
        "doc/teaching/how-a-signature-is-verified.md",
        "review 2321's G8-signature",
    ),
];

/// The paragraph opening that makes a paragraph a stage's declaration of what it depends on.
const NOTE: &str = "**Maintenance note.**";

/// One stamp's key: the walk's file name, the stage's name, the file's path from the root.
type Key = (String, String, String);

/// The walk's stages, by name, each with the files its maintenance notes name, as paths from
/// `root`. A stage's name is its heading up to the dash that introduces its subject, so that
/// retitling the subject does not orphan the stamp.
pub(crate) fn stages(root: &Path, text: &str) -> BTreeMap<String, BTreeSet<String>> {
    let mut stages: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut stage: Option<String> = None;
    let mut in_note = false;
    for line in text.lines() {
        if let Some(heading) = line.strip_prefix("## ") {
            let name = heading.split(" — ").next().unwrap_or(heading).trim();
            stage = Some(name.to_owned());
            in_note = false;
            continue;
        }
        if line.trim().is_empty() {
            in_note = false;
            continue;
        }
        if line.starts_with(NOTE) {
            in_note = true;
        }
        let Some(name) = stage.as_ref().filter(|_| in_note) else {
            continue;
        };
        let files = stages.entry(name.clone()).or_default();
        for word in words(line).into_iter().filter(|word| claims_a_path(word)) {
            let path = word.split("::").next().unwrap_or(word);
            let relative = located(root, path)
                .and_then(|found| {
                    found
                        .strip_prefix(root)
                        .ok()
                        .map(|relative| relative.to_string_lossy().replace('\\', "/"))
                })
                // A path that names nothing is check 1's fault, reported there; the stamp keeps
                // the name as written so the stage still says it depends on it.
                .unwrap_or_else(|| path.to_owned());
            files.insert(relative);
        }
    }
    stages
}

/// FNV-1a over 64 bits (the parameters Fowler, Noll and Vo publish), of `bytes` with every
/// carriage return before a line feed taken out.
fn fnv1a(hash: u64, bytes: &[u8]) -> u64 {
    const PRIME: u64 = 0x0000_0100_0000_01b3;
    let mut hash = hash;
    for (at, &byte) in bytes.iter().enumerate() {
        if byte == b'\r' && bytes.get(at.saturating_add(1)) == Some(&b'\n') {
            continue;
        }
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(PRIME);
    }
    hash
}

/// FNV-1a's offset basis.
const BASIS: u64 = 0xcbf2_9ce4_8422_2325;

/// The content hash of the file or directory at `path`, as sixteen hex digits: a directory is its
/// files' names and contents in path order.
pub(crate) fn content_hash(path: &Path) -> std::io::Result<String> {
    let mut hash = BASIS;
    if path.is_dir() {
        let mut files = Vec::new();
        collect_files(path, &mut files)?;
        files.sort();
        for file in files {
            let name = file.strip_prefix(path).unwrap_or(&file).to_string_lossy();
            hash = fnv1a(hash, name.replace('\\', "/").as_bytes());
            hash = fnv1a(hash, &fs::read(&file)?);
        }
    } else {
        hash = fnv1a(hash, &fs::read(path)?);
    }
    Ok(format!("{hash:016x}"))
}

/// Every file under `directory`, recursively.
fn collect_files(directory: &Path, files: &mut Vec<PathBuf>) -> std::io::Result<()> {
    for entry in fs::read_dir(directory)? {
        let path = entry?.path();
        if path.is_dir() {
            collect_files(&path, files)?;
        } else {
            files.push(path);
        }
    }
    Ok(())
}

/// The stamps in `text`: walk, stage, file and hash, tab-separated, `#` opening a comment.
pub(crate) fn parse(text: &str) -> Result<BTreeMap<Key, String>, String> {
    let mut stamps = BTreeMap::new();
    for (number, line) in text.lines().enumerate() {
        if line.starts_with('#') || line.trim().is_empty() {
            continue;
        }
        let fields: Vec<&str> = line.split('\t').collect();
        let [walk, stage, file, hash] = fields.as_slice() else {
            return Err(format!(
                "{STAMPS} line {}: four tab-separated fields, not {}",
                number.saturating_add(1),
                fields.len()
            ));
        };
        let key = ((*walk).to_owned(), (*stage).to_owned(), (*file).to_owned());
        if stamps.insert(key, (*hash).to_owned()).is_some() {
            return Err(format!(
                "{STAMPS} line {}: a second stamp for one walk, stage and file",
                number.saturating_add(1)
            ));
        }
    }
    Ok(stamps)
}

/// The stamps written out, header first and sorted.
pub(crate) fn render(stamps: &BTreeMap<Key, String>) -> String {
    let mut text = String::from(
        "# A teaching walk's stages, each with the content hash of every file its maintenance note\n\
         # depends on, as it stood when the stage was last re-read whole (A2193, ADR 5966).\n\
         # Written by tools/conformance/tests/teaching/stamps.rs and never by hand.\n\
         # walk\tstage\tfile\thash\n",
    );
    for ((walk, stage, file), hash) in stamps {
        for field in [walk, stage, file] {
            text.push_str(field);
            text.push('\t');
        }
        text.push_str(hash);
        text.push('\n');
    }
    text
}

/// The walk's file name, which is how a stamp names it.
fn walk_name(walk: &str) -> &str {
    walk.rsplit('/').next().unwrap_or(walk)
}

/// Everything that keeps `walk` (a path from `root`) from standing certified: a stage whose file
/// changed since its stamp, a file a stage names that no stamp holds, a stamp for a file or a
/// stage the walk no longer names.
pub(crate) fn faults(
    root: &Path,
    walk: &str,
    text: &str,
    stamps: &BTreeMap<Key, String>,
) -> Vec<String> {
    let name = walk_name(walk);
    let stages = stages(root, text);
    let mut faults = Vec::new();
    for (stage, files) in &stages {
        for file in files {
            let key = (name.to_owned(), stage.clone(), file.clone());
            let now = content_hash(&root.join(file));
            match (stamps.get(&key), now) {
                (_, Err(problem)) => faults.push(format!(
                    "{name} {stage}: `{file}` cannot be hashed ({problem})"
                )),
                (None, Ok(_)) => faults.push(format!(
                    "{name} {stage}: depends on `{file}`, which no stamp holds — re-read the \
                     stage whole and stamp it with {STAMP_VARIABLE}='{name}#{stage}'"
                )),
                (Some(stamped), Ok(hash)) if *stamped != hash => faults.push(format!(
                    "{name} {stage}: `{file}` changed since the stage was last re-read — re-read \
                     the stage whole, correct what it says, and stamp it with \
                     {STAMP_VARIABLE}='{name}#{stage}'"
                )),
                (Some(_), Ok(_)) => {}
            }
        }
    }
    for (walk_key, stage, file) in stamps.keys() {
        if walk_key != name {
            continue;
        }
        let named = stages.get(stage).is_some_and(|files| files.contains(file));
        if !named {
            faults.push(format!(
                "{name} {stage}: a stamp for `{file}`, which the stage's maintenance note no \
                 longer names — stamp the stage again with {STAMP_VARIABLE}='{name}#{stage}'"
            ));
        }
    }
    faults
}

/// `stamps` with the stage `only` of `walk` (every stage, where `only` is `None`) stamped afresh
/// from the files as they are, and what could not be hashed.
pub(crate) fn stamped(
    root: &Path,
    walk: &str,
    text: &str,
    only: Option<&str>,
    stamps: &BTreeMap<Key, String>,
) -> Result<BTreeMap<Key, String>, String> {
    let name = walk_name(walk);
    let stages = stages(root, text);
    if let Some(stage) = only.filter(|stage| !stages.contains_key(*stage)) {
        return Err(format!(
            "{name} has no stage `{stage}` with a maintenance note; it has {:?}",
            stages.keys().collect::<Vec<_>>()
        ));
    }
    let mut renewed: BTreeMap<Key, String> = stamps
        .iter()
        .filter(|((walk_key, stage, _), _)| {
            walk_key != name || only.is_some_and(|only| only != stage)
        })
        .map(|(key, hash)| (key.clone(), hash.clone()))
        .collect();
    for (stage, files) in &stages {
        if only.is_some_and(|only| only != stage) {
            continue;
        }
        for file in files {
            let hash = content_hash(&root.join(file))
                .map_err(|problem| format!("{name} {stage}: `{file}`: {problem}"))?;
            renewed.insert((name.to_owned(), stage.clone(), file.clone()), hash);
        }
    }
    Ok(renewed)
}

/// Stamps what [`STAMP_VARIABLE`] names, refusing a walk still in [`UNSTAMPED`], and prints the
/// lines that changed.
fn stamp_as_asked(
    request: &str,
    stamps: &BTreeMap<Key, String>,
) -> Result<BTreeMap<Key, String>, String> {
    let (walk_file, only) = match request.split_once('#') {
        Some((walk, stage)) => (walk, Some(stage)),
        None => (request, None),
    };
    let walk = WALKS
        .iter()
        .map(|(walk, _)| *walk)
        .find(|walk| walk_name(walk) == walk_file)
        .ok_or_else(|| format!("{STAMP_VARIABLE}={request}: no walk is named `{walk_file}`"))?;
    if let Some((_, group)) = UNSTAMPED.iter().find(|(unstamped, _)| *unstamped == walk) {
        return Err(format!(
            "{STAMP_VARIABLE}={request}: {walk_file} is in UNSTAMPED, waiting for {group}'s re-read; \
             take it out of that list in the change that lands the re-read, then stamp it"
        ));
    }
    let text = read(walk).map_err(|problem| format!("{walk}: {problem}"))?;
    let renewed = stamped(&repository_root(), walk, &text, only, stamps)
        .map_err(|problem| format!("{STAMP_VARIABLE}={request}: {problem}"))?;
    for (key, hash) in &renewed {
        if stamps.get(key) != Some(hash) {
            println!("stamped: {} {} `{}` {hash}", key.0, key.1, key.2);
        }
    }
    Ok(renewed)
}

#[test]
fn every_stamped_stage_was_read_after_its_files_last_changed() {
    let root = repository_root();
    let mut stamps = parse(&read(STAMPS).expect("the stamps file")).expect("the stamps parse");
    if let Some(request) = std::env::var_os(STAMP_VARIABLE) {
        stamps = stamp_as_asked(&request.to_string_lossy(), &stamps).expect("the stamp asked for");
        fs::write(root.join(STAMPS), render(&stamps)).expect("the stamps file is written");
    }

    let mut found = Vec::new();
    let known: BTreeSet<&str> = WALKS.iter().map(|(walk, _)| walk_name(walk)).collect();
    for (walk, _, _) in stamps.keys() {
        if !known.contains(walk.as_str()) {
            found.push(format!(
                "{STAMPS}: a stamp for `{walk}`, which is not a walk"
            ));
        }
    }
    for (walk, _) in WALKS {
        let name = walk_name(walk);
        if let Some((_, group)) = UNSTAMPED.iter().find(|(unstamped, _)| *unstamped == walk) {
            if stamps.keys().any(|(stamped, _, _)| stamped == name) {
                found.push(format!(
                    "{name} holds stamps but is still in UNSTAMPED for {group}: a walk is \
                     stamped only in the change that takes it out"
                ));
            }
            println!("unstamped: {name}, until {group}'s re-read lands");
            continue;
        }
        let text = read(walk).expect("the walk's text");
        found.extend(faults(&root, walk, &text, &stamps));
    }
    assert!(
        found.is_empty(),
        "a stamped walk's stage was not re-read after a file it depends on changed (A2193):\n{}",
        found.join("\n")
    );
}

/// Every walk, stamped or not, declares a dependency for each of its diagrams and names only files
/// that can be hashed, so that the round landing a re-read can stamp it without first mending the
/// declarations it stamps.
#[test]
fn every_stage_of_every_walk_declares_files_that_can_be_stamped() {
    let root = repository_root();
    let mut found = Vec::new();
    for (walk, owed) in WALKS {
        let stages = stages(&root, &read(walk).expect("the walk's text"));
        let declared = stages.values().filter(|files| !files.is_empty()).count();
        if declared != owed {
            found.push(format!(
                "{walk}: {declared} stages declare what they depend on, and it draws {owed} diagrams: {:?}",
                stages.keys().collect::<Vec<_>>()
            ));
        }
        for (stage, files) in &stages {
            for file in files {
                if let Err(problem) = content_hash(&root.join(file)) {
                    found.push(format!(
                        "{walk} {stage}: `{file}` cannot be hashed ({problem})"
                    ));
                }
            }
        }
    }
    assert!(found.is_empty(), "{}", found.join("\n"));
}

#[test]
fn every_unstamped_walk_is_a_walk() {
    for (walk, _) in UNSTAMPED {
        assert!(
            WALKS.iter().any(|(known, _)| *known == walk),
            "UNSTAMPED names {walk}, which WALKS does not"
        );
    }
}

/// The gate's own calibration, in a tree of its own: a stage stamped over two files passes; a
/// change planted in one fails naming that stage and not the other; a line-ending change alone does
/// not; a file added to the note fails until stamped; stamping the one stage mends it.
#[test]
fn a_change_planted_in_a_file_a_stage_depends_on_fails_until_the_stage_is_stamped() {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join("teaching-stamps-calibration");
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(root.join("crates/demo/src")).expect("the planted tree");
    let write = |file: &str, text: &str| fs::write(root.join(file), text).expect("a planted file");
    write("crates/demo/src/one.rs", "fn one() {}\n");
    write("crates/demo/src/two.rs", "fn two() {}\n");
    write("crates/demo/src/three.rs", "fn three() {}\n");
    let walk = "doc/teaching/demo.md";
    let text = "\
# A walk\n\n\
## Stage 1 — the first (`demo`)\n\n\
Prose that names `crates/demo/src/three.rs` outside a note, which the stamp does not read.\n\n\
**Maintenance note.** Depends on: `crates/demo/src/one.rs`\n\
(`one`). Redraw it when one changes.\n\n\
## Stage 2 — the second\n\n\
**Maintenance note.** Depends on: `crates/demo/src/two.rs`.\n";

    let stamps = stamped(&root, walk, text, None, &BTreeMap::new()).expect("stamped");
    assert_eq!(stamps.len(), 2, "one file a stage: {stamps:?}");
    assert_eq!(
        parse(&render(&stamps)).expect("the rendered stamps parse"),
        stamps
    );
    assert!(
        faults(&root, walk, text, &stamps).is_empty(),
        "freshly stamped"
    );

    write("crates/demo/src/one.rs", "fn one() {}\r\n");
    assert!(
        faults(&root, walk, text, &stamps).is_empty(),
        "a line ending is not a change"
    );

    write("crates/demo/src/one.rs", "fn one() { two() }\n");
    let found = faults(&root, walk, text, &stamps);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(
        found[0].contains("Stage 1") && found[0].contains("one.rs"),
        "{found:?}"
    );

    let grown = text.replace(
        "`crates/demo/src/two.rs`.",
        "`crates/demo/src/two.rs`, `crates/demo/src/three.rs`.",
    );
    let found = faults(&root, walk, &grown, &stamps);
    assert_eq!(
        found.len(),
        2,
        "the changed file and the unstamped one: {found:?}"
    );

    let restamped = stamped(&root, walk, &grown, Some("Stage 1"), &stamps).expect("stamped");
    let found = faults(&root, walk, &grown, &restamped);
    assert_eq!(found.len(), 1, "stage 2 is still owed: {found:?}");
    assert!(
        found[0].contains("Stage 2") && found[0].contains("three.rs"),
        "{found:?}"
    );

    let restamped = stamped(&root, walk, &grown, Some("Stage 2"), &restamped).expect("stamped");
    assert!(
        faults(&root, walk, &grown, &restamped).is_empty(),
        "both stages stamped"
    );
    assert_eq!(
        faults(&root, walk, text, &restamped).len(),
        1,
        "a stamp the note dropped is named"
    );
    assert!(stamped(&root, walk, text, Some("Stage 9"), &stamps).is_err());
    let _ = fs::remove_dir_all(&root);
}
