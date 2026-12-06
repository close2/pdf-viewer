//! `quorra-print` run as a person runs it, on any system: `--dry-run` writes the package the queue
//! would be given, and these tests read it back (ADR 4428 point 1, ADR 4527). The spool itself is
//! Windows', and CI's `windows-latest` job prints these documents to "Microsoft Print to PDF".
#![expect(
    clippy::expect_used,
    reason = "test code: a fixture that cannot exercise the rule must fail loudly rather than pass \
              by doing nothing"
)]

#[path = "support/fixtures.rs"]
mod fixtures;

use std::path::PathBuf;
use std::process::Command;

/// A directory of this test's own, emptied first.
fn scratch(name: &str) -> PathBuf {
    let directory =
        std::env::temp_dir().join(format!("quorra-print-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&directory);
    std::fs::create_dir_all(&directory).expect("a scratch directory");
    directory
}

/// The program's exit status and standard output for `arguments`.
fn run(arguments: &[&str]) -> (i32, String, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_quorra-print"))
        .args(arguments)
        .output()
        .expect("quorra-print runs");
    (
        out.status.code().expect("an exit status"),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

/// The program's exit status and standard output for `arguments`, with `input` on its standard
/// input.
fn run_with_input(arguments: &[&str], input: &[u8]) -> (i32, String, String) {
    use std::io::Write as _;
    let mut child = Command::new(env!("CARGO_BIN_EXE_quorra-print"))
        .args(arguments)
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .expect("quorra-print runs");
    child
        .stdin
        .take()
        .expect("a piped standard input")
        .write_all(input)
        .expect("the input is written");
    let out = child.wait_with_output().expect("quorra-print ends");
    (
        out.status.code().expect("an exit status"),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

/// `clear` encrypted by §7.6.4's standard security handler under the user password `user`, every
/// object of it copied into the encrypted file.
fn encrypted(clear: &[u8], user: &str) -> Vec<u8> {
    use pdf_syntax::serialize::{Assembly, Form, Options};
    let source =
        pdf_syntax::Document::open_with_limits(clear.to_vec(), pdf_syntax::Limits::DEFAULT)
            .expect("the fixture opens");
    let mut assembly = Assembly::new(vec![&source]);
    for number in 1..=64 {
        let id = pdf_syntax::ObjectId::new(number, 0);
        if matches!(source.get(id), pdf_syntax::Object::Null) {
            break;
        }
        assembly.copy(0, id).expect("the assembly takes it");
    }
    assembly.set_root(pdf_syntax::ObjectId::new(1, 0));
    let mut out = Vec::new();
    pdf_syntax::serialize_encrypted(
        &assembly,
        pdf_syntax::Version { major: 1, minor: 7 },
        Options::new(Form::of(&source)),
        &pdf_syntax::Protection {
            user_password: user,
            owner_password: "the owner's",
            access: pdf_syntax::Access::ALL,
            encrypt_metadata: true,
        },
        &mut pdf_syntax::SystemEntropy,
        &mut out,
    )
    .expect("the fixture is encrypted");
    out
}

/// `bytes` written as `name` under `directory`, as a path string.
fn file(directory: &std::path::Path, name: &str, bytes: &[u8]) -> String {
    let path = directory.join(name);
    std::fs::write(&path, bytes).expect("the fixture writes");
    path.to_string_lossy().into_owned()
}

#[test]
fn pdfium_932s_shape_dry_runs_to_a_package_holding_every_field_value() {
    let directory = scratch("form");
    let form = file(&directory, "form.pdf", &fixtures::filled_form());
    let out = directory.join("form.xps");
    let out = out.to_string_lossy();
    let (status, report, errors) = run(&["--dry-run", &out, &form]);
    assert_eq!(status, 0, "{report}{errors}");
    assert!(
        report.contains("confinement: Windows confinement is not installed"),
        "{report}"
    );
    let package = std::fs::read(out.as_ref()).expect("the package was written");
    let pages = print_job::xps::read_pages(&package, &print_job::xps::Limits::default())
        .expect("the package reads back");
    assert_eq!(pages.len(), 1);
    let read: String = pages[0]
        .glyphs
        .iter()
        .map(|glyph| glyph.text.as_str())
        .collect();
    for value in fixtures::VALUES {
        assert!(read.contains(value), "{value} in {read:?}");
    }
}

/// ADR 4570: a Type 3 glyph whose description paints one fill is a glyph of a run over a font
/// rebuilt from that fill, carrying its text; one that paints two stays two paths.
#[test]
fn a_type_3_glyph_of_one_fill_prints_as_text_and_one_of_two_as_paths() {
    let directory = scratch("type3");
    let document = file(&directory, "type3.pdf", &fixtures::type3_text());
    let out = directory.join("type3.xps");
    let out = out.to_string_lossy();
    let (status, report, errors) = run(&["--dry-run", &out, &document]);
    assert_eq!(status, 0, "{report}{errors}");
    let package = std::fs::read(out.as_ref()).expect("the package was written");
    let pages = print_job::xps::read_pages(&package, &print_job::xps::Limits::default())
        .expect("the package reads back");
    let read: String = pages[0]
        .glyphs
        .iter()
        .map(|glyph| glyph.text.as_str())
        .collect();
    assert_eq!(read, "aa", "the one-fill glyphs' text, and nothing of b's");
    assert_eq!(pages[0].glyphs.len(), 2, "{:?}", pages[0].glyphs);
}

#[test]
fn table_147s_duplex_is_the_tickets_and_its_copies_need_the_readers_word() {
    let directory = scratch("vector");
    let page = file(&directory, "vector.pdf", &fixtures::vector_page());
    let out = directory.join("vector.xps").to_string_lossy().into_owned();
    let (status, report, errors) = run(&["--dry-run", &out, &page]);
    assert_eq!(status, 0, "{report}{errors}");
    // ADR 4546: §12.2 states `/NumCopies` for the print dialogue, and a silent job, which opens
    // none, says the request and prints the queue's count.
    assert!(report.contains("copies: the queue's DEVMODE"), "{report}");
    assert!(
        report.contains("the document's /NumCopies asks for 2"),
        "{report}"
    );
    assert!(
        report.contains("resolution: 300 dpi (the printer states none"),
        "{report}"
    );
    assert!(report.contains("duplex: Simplex (Table 147)"), "{report}");
    assert!(report.contains("paper: the queue's DEVMODE"), "{report}");
    let (status, report, _) = run(&[
        "--dry-run",
        &out,
        "--copies",
        "3",
        "--paper",
        "Letter",
        &page,
    ]);
    assert_eq!(status, 0, "{report}");
    assert!(report.contains("copies: 3 (option)"), "{report}");
    assert!(
        !report.contains("/NumCopies asks"),
        "the reader's count answers the request: {report}"
    );
    assert!(report.contains("paper: Letter (option)"), "{report}");
    let read = print_job::xps::read_pages(
        &std::fs::read(&out).expect("the package was written"),
        &print_job::xps::Limits::default(),
    )
    .expect("the package reads back");
    let text: String = read[0]
        .glyphs
        .iter()
        .map(|glyph| glyph.text.as_str())
        .collect();
    assert_eq!(text.replace(' ', ""), fixtures::LINE.replace(' ', ""));
}

#[test]
fn a_silent_job_refuses_a_loss_unless_the_reader_states_a_level() {
    let directory = scratch("stamp");
    let stamp = file(&directory, "stamp.pdf", &fixtures::unprintable_stamp());
    let out = directory.join("stamp.xps").to_string_lossy().into_owned();
    let (status, report, _) = run(&["--dry-run", &out, &stamp]);
    assert_eq!(status, 5, "{report}");
    assert!(report.contains("refused: page 1: "), "{report}");
    assert!(!std::path::Path::new(&out).exists(), "nothing was written");
    let (status, report, _) = run(&["--dry-run", &out, "--restrictions", "on", &stamp]);
    assert_eq!(status, 4, "{report}");
    let (status, report, _) = run(&["--dry-run", &out, "--restrictions=warn", &stamp]);
    assert_eq!(status, 1, "{report}");
    assert!(report.contains("printed with a loss: page 1: "), "{report}");
    let (status, report, _) = run(&["--dry-run", &out, "--restrictions=off", &stamp]);
    assert_eq!(status, 0, "{report}");
}

#[test]
fn each_status_is_rfc_0017s() {
    let directory = scratch("statuses");
    let form = file(&directory, "form.pdf", &fixtures::filled_form());
    assert_eq!(run(&[]).0, 2, "no document");
    assert_eq!(run(&["--copies", "0", &form]).0, 2, "a malformed option");
    assert_eq!(run(&["--help"]).0, 0);
    let (status, _, errors) = run(&["--raster", &form]);
    assert_eq!(status, 9, "{errors}");
    assert!(errors.contains("not built yet"), "{errors}");
    let out = directory.join("x.xps").to_string_lossy().into_owned();
    assert_eq!(
        run(&["--choose", "--dry-run", &out, &form]).0,
        2,
        "a dry run has no dialog"
    );
    assert_eq!(
        run(&["--dpi", "600", "--dry-run", &out, &form]).0,
        0,
        "--dpi"
    );
    let missing = directory.join("missing.pdf");
    assert_eq!(run(&[&missing.to_string_lossy()]).0, 3, "no such file");
    let broken = file(&directory, "broken.pdf", b"not a PDF at all");
    assert_eq!(run(&[&broken]).0, 3, "not a document");
    assert_eq!(
        run(&["--dry-run", &out, "--pages", "2", &form]).0,
        2,
        "no such page"
    );
}

#[test]
fn an_encrypted_document_opens_with_the_password_on_standard_input_and_no_other() {
    let directory = scratch("password");
    let locked = file(
        &directory,
        "locked.pdf",
        &encrypted(&fixtures::vector_page(), "Ada"),
    );
    let out = directory.join("locked.xps").to_string_lossy().into_owned();
    let (status, report, _) = run(&["--dry-run", &out, &locked]);
    assert_eq!(status, 3, "{report}");
    assert!(report.contains("--password-stdin reads it"), "{report}");
    let (status, report, _) = run_with_input(
        &["--password-stdin", "--dry-run", &out, &locked],
        b"Lovelace\n",
    );
    assert_eq!(status, 3, "{report}");
    assert!(report.contains("opens neither"), "{report}");
    let (status, report, errors) = run_with_input(
        &["--password-stdin", "--dry-run", &out, &locked],
        b"Ada\r\n",
    );
    assert_eq!(status, 0, "{report}{errors}");
    let read = print_job::xps::read_pages(
        &std::fs::read(&out).expect("the package was written"),
        &print_job::xps::Limits::default(),
    )
    .expect("the package reads back");
    let text: String = read[0]
        .glyphs
        .iter()
        .map(|glyph| glyph.text.as_str())
        .collect();
    assert_eq!(text.replace(' ', ""), fixtures::LINE.replace(' ', ""));
}

/// Off Windows `--choose` and `--wait` reach the print system, which says it is not there.
#[cfg(not(windows))]
#[test]
fn off_windows_the_dialog_and_the_wait_are_status_7_and_say_why() {
    let directory = scratch("choose");
    let form = file(&directory, "form.pdf", &fixtures::filled_form());
    for option in ["--choose", "--wait=5"] {
        let (status, report, _) = run(&[option, &form]);
        assert_eq!(status, 7, "{option}: {report}");
        assert!(
            report.contains("this build has no Windows print system"),
            "{option}: {report}"
        );
    }
}

/// Off Windows the job is checked and written up to the spool, and then says why it stops.
#[cfg(not(windows))]
#[test]
fn off_windows_a_spool_is_status_7_and_says_why() {
    let directory = scratch("spool");
    let form = file(&directory, "form.pdf", &fixtures::filled_form());
    let (status, report, _) = run(&[&form]);
    assert_eq!(status, 7, "{report}");
    assert!(
        report.contains("this build has no Windows print system"),
        "{report}"
    );
}

/// `--native-colour` (ADRs 4618 and 4619): the job says it took native colour, the package carries
/// the fixture's `ICCBased` colours under one profile part and reads back, and its text is kept.
#[test]
fn native_colour_sends_iccbased_colours_under_the_documents_profile() {
    let directory = scratch("native-colour");
    let page = file(&directory, "icc.pdf", &fixtures::iccbased_colour());
    let out = directory.join("icc.xps").to_string_lossy().into_owned();
    let (status, report, errors) = run(&["--native-colour", "--dry-run", &out, &page]);
    assert_eq!(status, 0, "{report}{errors}");
    assert!(report.contains("native colour: "), "{report}");
    assert!(report.contains("(1 profile parts)"), "{report}");
    let read = print_job::xps::read_pages(
        &std::fs::read(&out).expect("the package was written"),
        &print_job::xps::Limits::default(),
    )
    .expect("the package reads back");
    let text: String = read[0]
        .glyphs
        .iter()
        .map(|glyph| glyph.text.as_str())
        .collect();
    assert_eq!(text.replace(' ', ""), fixtures::ICC_LINE.replace(' ', ""));
    let (status, report, _) = run(&["--dry-run", &out, &page]);
    assert_eq!(status, 0, "{report}");
    assert!(
        !report.contains("native colour: "),
        "off by default: {report}"
    );
}

/// `--native-colour` over the two `DeviceCMYK` fixtures (ADR 4621): each package carries one
/// profile part, the output intent's or the `/DefaultCMYK`'s, and keeps the black line's text.
#[test]
fn native_colour_sends_device_cmyk_under_the_stated_profile() {
    let directory = scratch("native-cmyk");
    for (name, bytes) in [
        ("intent", fixtures::devicecmyk_intent()),
        ("default", fixtures::defaultcmyk_colour()),
    ] {
        let page = file(&directory, &format!("{name}.pdf"), &bytes);
        let out = directory
            .join(format!("{name}.xps"))
            .to_string_lossy()
            .into_owned();
        let (status, report, errors) = run(&["--native-colour", "--dry-run", &out, &page]);
        assert_eq!(status, 0, "{name}: {report}{errors}");
        assert!(report.contains("(1 profile parts)"), "{name}: {report}");
        let read = print_job::xps::read_pages(
            &std::fs::read(&out).expect("the package was written"),
            &print_job::xps::Limits::default(),
        )
        .expect("the package reads back");
        let text: String = read[0]
            .glyphs
            .iter()
            .map(|glyph| glyph.text.as_str())
            .collect();
        assert_eq!(
            text.replace(' ', ""),
            fixtures::CMYK_LINE.replace(' ', ""),
            "{name}"
        );
    }
}

/// ADRs 4702 and 4703 from the command line: the two mesh fixtures CI prints on Windows dry-run to
/// packages whose report names no region, and the meshes read back as meshes.
#[test]
fn a_mesh_shading_dry_runs_to_brushes_with_no_region() {
    let directory = scratch("meshes");
    for (name, bytes) in [
        ("triangle-mesh", fixtures::triangle_mesh()),
        ("patch-mesh", fixtures::patch_mesh()),
    ] {
        let page = file(&directory, &format!("{name}.pdf"), &bytes);
        let out = directory
            .join(format!("{name}.xps"))
            .to_string_lossy()
            .into_owned();
        let (status, report, errors) = run(&["--dry-run", &out, &page]);
        assert_eq!(status, 0, "{name}: {report}{errors}");
        let read = print_job::xps::read_pages(
            &std::fs::read(&out).expect("the package was written"),
            &print_job::xps::Limits::default(),
        )
        .expect("the package reads back");
        assert!(
            read[0].list.commands().iter().any(|command| matches!(
                command,
                pdf_render::Command::Fill { paint: pdf_render::Paint::Shading(shading), .. }
                    if matches!(shading.kind.as_ref(), pdf_render::ShadingKind::Mesh { .. })
            )),
            "{name}: {report}"
        );
        assert!(
            !read[0]
                .list
                .commands()
                .iter()
                .any(|command| matches!(command, pdf_render::Command::Image { .. })),
            "{name}: no region: {report}"
        );
    }
}
