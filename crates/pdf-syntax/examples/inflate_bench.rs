//! Inflates every `FlateDecode` stream of the named documents, through the filter a page reads
//! them with, and says how fast.
//!
//! The instrument of `doc/questions/A1129`'s comparison: the same source built once on each of
//! `flate2`'s two pure-Rust backends — `zlib-rs`, which carries `unsafe`, and `miniz_oxide`,
//! which forbids it — by the workspace's one `flate2` line, and the two builds run alternately
//! over the same streams (ADR 4259). ISO 32000-2 §7.4.4 is the filter; the stream's predictor
//! is not applied, because the question is the inflater's and the predictor is this tree's own.
//!
//! ```sh
//! cargo build --release -p pdf-syntax --example inflate_bench
//! target/release/examples/inflate_bench [--passes N] <file.pdf | directory>…
//! ```
//!
//! A directory is walked for `*.pdf`. Each pass inflates every stream once, each with a decoder
//! of its own as the page path makes one, after one untimed pass that reads the files' pages into
//! memory. The line `output` is a hash of every decoded byte, so two builds that print the same
//! one decoded the same bytes: a backend that is faster because it stopped early shows here.
use std::hash::{DefaultHasher, Hasher};
use std::path::{Path, PathBuf};
use std::time::Instant;

use pdf_syntax::{Document, Limits, Object};

/// The passes timed when `--passes` does not say: enough that one disturbed pass is visible as
/// the odd one out beside the others.
const DEFAULT_PASSES: usize = 5;

#[expect(
    clippy::print_stdout,
    reason = "a measurement tool's output is its readings"
)]
fn main() -> Result<(), String> {
    let mut passes = DEFAULT_PASSES;
    let mut roots = Vec::new();
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        if arg == "--passes" {
            let count = args.next().ok_or("--passes needs a number")?;
            passes = count
                .parse()
                .map_err(|e| format!("--passes {count}: {e}"))?;
        } else {
            roots.push(PathBuf::from(arg));
        }
    }
    if roots.is_empty() {
        return Err("name at least one document or directory".to_owned());
    }

    let mut files = Vec::new();
    for root in &roots {
        collect(root, &mut files)?;
    }
    files.sort();
    let streams = flate_streams(&files);
    let encoded: usize = streams.iter().map(Vec::len).sum();

    // The untimed pass: it says which streams this build decodes whole, and what they decode to.
    let mut decoded = 0usize;
    let mut whole = 0usize;
    let mut hasher = DefaultHasher::new();
    for data in &streams {
        if let Some(out) = inflate(data) {
            whole = whole.saturating_add(1);
            decoded = decoded.saturating_add(out.len());
            hasher.write(&out);
        }
    }
    println!(
        "inflate: {} files, {} Flate streams, {whole} decoded whole, {encoded} bytes in, \
         {decoded} bytes out, output {:016x}",
        files.len(),
        streams.len(),
        hasher.finish()
    );

    for pass in 1..=passes {
        let start = Instant::now();
        let mut out_bytes = 0usize;
        for data in &streams {
            out_bytes = out_bytes.saturating_add(inflate(data).map_or(0, |out| out.len()));
        }
        let seconds = start.elapsed().as_secs_f64();
        #[expect(
            clippy::cast_precision_loss,
            reason = "a byte count well under 2^52 printed as megabytes"
        )]
        let megabytes = out_bytes as f64 / 1.0e6;
        println!(
            "inflate: pass {pass}: {:.3} ms, {:.1} MB/s out",
            seconds * 1.0e3,
            megabytes / seconds
        );
    }
    Ok(())
}

/// `FlateDecode` through the filter's own entry point, under the default bounds.
fn inflate(data: &[u8]) -> Option<std::sync::Arc<[u8]>> {
    pdf_syntax::filter::decode(b"FlateDecode", data, None, Limits::default())
}

/// The `*.pdf` files under `root`, or `root` itself when it is a file.
fn collect(root: &Path, files: &mut Vec<PathBuf>) -> Result<(), String> {
    if root.is_file() {
        files.push(root.to_path_buf());
        return Ok(());
    }
    let entries = std::fs::read_dir(root).map_err(|e| format!("{}: {e}", root.display()))?;
    for entry in entries {
        let path = entry
            .map_err(|e| format!("{}: {e}", root.display()))?
            .path();
        if path.is_dir() {
            collect(&path, files)?;
        } else if path
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("pdf"))
        {
            files.push(path);
        }
    }
    Ok(())
}

/// The still-encoded bytes of every indirect stream whose first filter is `FlateDecode`.
///
/// A document that does not open, and a stream that could not be decrypted, contribute nothing:
/// the comparison is between inflaters over the same bytes, not between readers of damage.
fn flate_streams(files: &[PathBuf]) -> Vec<Vec<u8>> {
    let mut streams = Vec::new();
    for path in files {
        let Ok(bytes) = std::fs::read(path) else {
            continue;
        };
        let Ok(document) = Document::open(bytes) else {
            continue;
        };
        let numbers: Vec<u32> = document.xref().object_numbers().collect();
        for number in numbers {
            let Object::Stream(stream) = document.get(document.defined_id(number)) else {
                continue;
            };
            if stream.decryption_failed || !first_filter_is_flate(&document, &stream.dict) {
                continue;
            }
            streams.push(stream.data.to_vec());
        }
    }
    streams
}

/// Whether `/Filter` names `FlateDecode` first (Table 5; §8.9.7's abbreviations are an inline
/// image's, never an indirect stream's).
fn first_filter_is_flate(document: &Document, dict: &pdf_syntax::Dictionary) -> bool {
    let first = match document.get_key(dict, "Filter") {
        Object::Name(name) => Some(name),
        Object::Array(items) => match items.first().map(|item| document.resolve(item)) {
            Some(Object::Name(name)) => Some(name),
            _ => None,
        },
        _ => None,
    };
    first.is_some_and(|name| name.as_bytes() == b"FlateDecode")
}
