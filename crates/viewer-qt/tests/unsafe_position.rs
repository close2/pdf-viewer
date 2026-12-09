//! Where this crate's `unsafe` is, checked by reading the crate's own sources back.
//!
//! Every crate in this tree that touches PDF bytes holds `#![forbid(unsafe_code)]`, and
//! `viewer-gtk` holds it too. **This crate cannot**, because `#[cxx::bridge]` expands to
//! `unsafe extern "C"` declarations, `unsafe` blocks and `#[export_name]` functions, and a
//! `forbid` cannot be lifted by an inner `allow` — which is the whole point of `forbid`.
//!
//! `doc/todo/30` reserves the permission for `viewer-ffi` alone, so a crate that takes it early
//! owes a check rather than a promise. That is what this file is: **a `deny` with one exemption
//! is a rule with a hole in it, and a hole nobody measures is a hole that grows.**
//!
//! The position these tests fix is exact, and it is not "no `unsafe` here":
//!
//! - the crate root denies `unsafe_code` and lifts it once, on `mod bridge`;
//! - **the whole crate contains one hand-written `unsafe` token**, and it is the
//!   `unsafe extern "C++"` block header in `src/bridge.rs`. That token is `cxx`'s requirement
//!   that the author assert the declared C++ signatures are the ones C++ actually has and are
//!   safe to call with those types — which is a real obligation, discharged by `cpp/host.h`
//!   declaring exactly one function and `cpp/window.cpp` defining it;
//! - every other `unsafe` in the compiled crate is the macro's expansion, which no source line
//!   contains.
//!
//! Reading source text is a blunt instrument and it is the right one here: the property being
//! asserted is about what a person wrote, and no compiler-visible fact distinguishes a macro's
//! `unsafe` from an author's.
//!
//! Only `src/` and `build.rs` are read — what is compiled into the library and the binary. An
//! integration test is its own crate and carries none of the library's attributes, which is why
//! this file states its own.

#![deny(unsafe_code)]

use std::path::{Path, PathBuf};

/// What a Rust item declaration starts with.
///
/// Attributes in this crate span several lines, so the item an exemption attaches to is the first
/// *declaration* after it — which is what an attribute binds to in Rust.
const DECLARATIONS: [&str; 8] = [
    "mod ", "pub ", "fn ", "use ", "struct ", "enum ", "impl ", "const ",
];

/// Every `.rs` file that becomes part of this crate's library or its binary.
fn sources() -> Vec<PathBuf> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut found = vec![root.join("build.rs")];
    let mut stack = vec![root.join("src")];
    while let Some(path) = stack.pop() {
        if path.is_dir() {
            let Ok(entries) = std::fs::read_dir(&path) else {
                continue;
            };
            for entry in entries.flatten() {
                stack.push(entry.path());
            }
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            found.push(path);
        }
    }
    found.sort();
    found
}

/// A line with its comments and the lint's own name removed, so that only code is left.
///
/// The lint is called `unsafe_code` and the attributes that mention it are the *statement of the
/// rule* rather than a use of the permission, so they are taken out before the token is looked
/// for. Documentation goes for the same reason: this crate's prose says the word repeatedly.
fn code_only(line: &str) -> String {
    let without_comment = match line.find("//") {
        Some(at) => &line[..at],
        None => line,
    };
    without_comment.replace("unsafe_code", "")
}

/// Every source line of this crate that uses the permission, with where it is.
fn lines_using_the_permission() -> Vec<(PathBuf, usize, String)> {
    let mut found = Vec::new();
    for path in sources() {
        let Ok(text) = std::fs::read_to_string(&path) else {
            continue;
        };
        for (number, line) in text.lines().enumerate() {
            if code_only(line).contains("unsafe") {
                found.push((
                    path.clone(),
                    number.saturating_add(1),
                    line.trim().to_owned(),
                ));
            }
        }
    }
    found
}

#[test]
fn the_crate_contains_exactly_one_hand_written_unsafe_and_it_is_the_bridges_own() {
    let found = lines_using_the_permission();
    let described: Vec<String> = found
        .iter()
        .map(|(path, number, line)| {
            let named = path
                .file_name()
                .map_or_default(|name| name.to_string_lossy().into_owned());
            // The file and the token, not the line number: what is being fixed is *where* and
            // *what*, and a test that also pinned the line would fail on every paragraph added
            // above it, which teaches a later change to loosen the assertion rather than read it.
            let _ = number;
            format!("{named}: {line}")
        })
        .collect();
    assert_eq!(
        described,
        // The `cxx` block header, which is the author asserting that `cpp/host.h`'s declaration
        // matches what C++ defines. Anything else appearing here is a line to argue about rather
        // than a line to allow.
        vec![r#"bridge.rs: unsafe extern "C++" {"#.to_owned()],
        "this crate's `unsafe` is one token in one place"
    );
}

#[test]
fn the_exemption_is_one_line_and_it_is_the_bridge() {
    let lib = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("src/lib.rs"))
        .expect("this crate has a lib.rs");
    let code: String = lib.lines().map(code_only).collect::<Vec<_>>().join("\n");
    assert_eq!(
        code.matches("#![deny()]").count(),
        1,
        "the crate root denies it"
    );
    assert_eq!(
        code.matches("#[expect()]").count(),
        1,
        "and lifts the denial exactly once"
    );
    // And the one lift is attached to the bridge rather than to the crate, to a function, or to
    // anything a later change might add beside it. Read over the *code* lines, because the
    // documentation above quotes the attribute and a text search would find the quotation first.
    let code_lines: Vec<String> = lib.lines().map(code_only).collect();
    let Some(at) = code_lines
        .iter()
        .position(|line| line.contains("#[expect()]"))
    else {
        unreachable!("the count above found one");
    };
    let next_item = code_lines
        .iter()
        .skip(at.saturating_add(1))
        .map(|line| line.trim().to_owned())
        .find(|line| DECLARATIONS.iter().any(|start| line.starts_with(start)))
        .unwrap_or_default();
    assert_eq!(next_item, "mod bridge;", "the exemption names the bridge");
}

/// And no crate the workspace does not name gained the permission alongside it.
///
/// `doc/todo/30`'s rule is about the tree rather than about one crate, so the check that matters is
/// the one that would notice another exemption appearing somewhere else. The list has **eight**
/// names on it — this crate, `viewer-ffi` (ADR 0247), `pdf-vfs-ffi` (ADR 0868),
/// `inherited-descriptors` (ADRs 1945, 3361), `viewer-display-link` (ADR 2857),
/// `print-windows` (ADR 4525), `darwin-sandbox` (ADRs 4521, 4522) and `windows-sandbox` (ADR
/// 5285) — the first six each with a
/// test of its own on where its `unsafe` sits: this file, `crates/viewer-ffi/tests/unsafe_position.rs`,
/// which additionally asserts that every crate touching PDF bytes still *forbids* the permission,
/// `crates/pdf-vfs-ffi/tests/unsafe_position.rs`, `crates/inherited-descriptors/tests/callers.rs`
/// and `crates/print-windows/tests/unsafe_position.rs`.
///
/// **Why `pdf-vfs-ffi` is the third name.** It is RFC 0003's C ABI over `pdf-vfs` — the boundary a
/// KIO worker forwards over, because RFC 0003 section 7 records that KF6 admits no Rust worker and
/// `KIO::WorkerBase` is a C++ class. It is the *same* reason the first name is on the list: a C
/// caller cannot be handed a `Result` or an owned `Vec`, so something has to hold raw pointers, and
/// `doc/todo/30`'s rule is that the something is one module with a test on where its `unsafe` sits.
/// `crates/pdf-vfs-ffi/tests/unsafe_position.rs` is that test, and ADR 0868 is the record.
///
/// The rule this list enforces is unchanged and is worth restating rather than assuming: **no
/// crate that touches PDF bytes lifts the denial in the code that reads them**, and none of these
/// six does — `pdf-vfs-ffi` parses nothing at all, because RFC 0003 section 6 puts every byte of
/// parsing in a confined process.
///
/// **The fourth name is every confined helper's first statement, and the owner's answers are why**
/// (`doc/questions/A430`, `doc/questions/A979`, ADRs 1945 and 3361): `pdf-sandbox-worker`,
/// `pdf-view-worker`, `pdf-script-worker`, `pdf-media-worker` and `quorra-sound` each close the
/// descriptors they inherited as `main`'s first statement, before a byte of input, in one
/// `close_range` that only an `unsafe` call can make. The call is `inherited-descriptors`' alone,
/// so each program forbids the permission, and a new helper that closes what it inherited calls the
/// same function rather than adding a name here; that crate's `tests/callers.rs` pins where its one
/// lift is and that every call is a helper's first statement.
///
/// **The fifth name is `viewer-display-link`, and ADR 2857 is its record**: `CADisplayLink` is
/// reached only by Objective-C messages, which are `unsafe` calls, so its `macos` module lifts the
/// denial and the crate's root denies it everywhere else. It reads no PDF bytes — it counts the
/// display's refreshes and wakes a window — so the rule above is untouched.
///
/// **The sixth name is `print-windows`, and ADR 4525 is its record**: Windows' print system —
/// `winspool`, COM and the Print Document Package API — is reached only by `unsafe` calls, so its
/// `abi` module, compiled for Windows alone, lifts the denial and the library's root denies it
/// everywhere else. What crosses into it is a package this tree wrote, a ticket and names; the
/// executable beside it, which reads the document, forbids the permission (RFC 0017 §4.1).
///
/// **The seventh name is `darwin-sandbox`, and ADR 4522 is its record**: the two macOS calls a
/// confined worker's lockdown and its starting process's watch need — `sandbox_init(3)` and
/// `proc_pid_rusage` — have no crate written for them, as Linux's have in `seccompiler`, `landlock`
/// and `rustix`, so they are bound here, and `pdf-sandbox`, which decodes, keeps its `forbid`
/// (ADR 4521). Its root denies the permission and its `macos` module alone lifts it, as
/// `viewer-display-link`'s does; it reads no PDF byte.
///
/// **The eighth name is `windows-sandbox`, and ADR 5285 is its record**: the Windows layers a
/// confined worker is started under — a job object, win32k refused, an `AppContainer` and a
/// restricted token — and the read-backs it asks of itself, which `print-windows`' `abi` module
/// made for the print worker alone until `pdf-sandbox`'s decoder needed the same ones and could
/// not depend on that crate. Its root denies the permission and its `windows` module alone lifts
/// it; it reads no PDF byte. A ninth name is a change to a rule the project owner stated, and it
/// belongs in an ADR rather than in a commit that widens this list.
#[test]
fn only_the_named_crates_in_the_tree_lift_the_denial() {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let Ok(entries) = std::fs::read_dir(&crates) else {
        println!("skipped: the crates directory is not readable from here");
        return;
    };
    let mut lifting = Vec::new();
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        let mut stack = vec![entry.path().join("src")];
        while let Some(path) = stack.pop() {
            if path.is_dir() {
                let Ok(inner) = std::fs::read_dir(&path) else {
                    continue;
                };
                for one in inner.flatten() {
                    stack.push(one.path());
                }
            } else if path.extension().is_some_and(|extension| extension == "rs") {
                let Ok(text) = std::fs::read_to_string(&path) else {
                    continue;
                };
                // Both spellings, because the property is *who lifts the denial* rather than
                // which attribute spells it: `clippy::allow_attributes` (ADR 1042) makes the
                // `allow` form a build failure, and a sweep that reads only the form in use
                // today would go quiet the day the other one came back. Read with the white
                // space taken out and up to the lint's name, so that a lift with a `reason`
                // across several lines is a lift too (ADR 1945).
                let text: String = text.split_whitespace().collect();
                if ["#[expect(unsafe_code", "#![expect(unsafe_code"]
                    .iter()
                    .chain(["#[allow(unsafe_code", "#![allow(unsafe_code"].iter())
                    .any(|form| text.contains(form))
                {
                    lifting.push(name.clone());
                    break;
                }
            }
        }
    }
    lifting.sort();
    lifting.dedup();
    assert_eq!(
        lifting,
        vec![
            "darwin-sandbox".to_owned(),
            "inherited-descriptors".to_owned(),
            "pdf-vfs-ffi".to_owned(),
            "print-windows".to_owned(),
            "viewer-display-link".to_owned(),
            "viewer-ffi".to_owned(),
            "viewer-qt".to_owned(),
            "windows-projection".to_owned(),
            "windows-sandbox".to_owned(),
        ],
        "only the two C ABIs, the crate with the C++ bridge, the helpers' shared close, the \
         macOS display link, Windows' print calls, the macOS confinement's two calls, the \
         Windows confinement's layers and Windows' projected file system (ADR 5477) lift it"
    );
}
