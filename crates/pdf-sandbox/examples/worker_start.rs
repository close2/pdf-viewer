//! How long a worker's start costs with Windows' layers and without them (ADRs 5285, 5309).
//!
//! Each run starts `pdf-sandbox-worker` beside this example's directory — or the program named
//! after a profile, under that profile's layers and ceiling — gives it nothing on its
//! standard input and waits for its end: created, confined, greeted and gone, which is the start a
//! page's first image pays before its decode. The confined start is
//! `pdf_sandbox::lockdown::run_under`, the start every worker is given; the other is
//! an ordinary process. Interleaved, so that a machine's drift reaches both alike; the first of
//! each is a cold start and is printed apart.
//!
//! `cargo run --release -p pdf-sandbox --example worker_start -- [runs [profile program]]`, the
//! profile one of `decoder`, `interpreter`, `script` and `media`; Windows only.

#[cfg(windows)]
fn main() {
    use std::process::{Command, Stdio};
    use std::time::{Duration, Instant};

    let runs: usize = std::env::args()
        .nth(1)
        .and_then(|runs| runs.parse().ok())
        .unwrap_or(21)
        .max(2);
    let profile = match std::env::args().nth(2).as_deref() {
        None | Some("decoder") => pdf_sandbox::lockdown::Profile::Decoder,
        Some("interpreter") => pdf_sandbox::lockdown::Profile::Interpreter,
        Some("script") => pdf_sandbox::lockdown::Profile::Script,
        Some("media") => pdf_sandbox::lockdown::Profile::Media,
        Some(other) => {
            eprintln!("no profile is called {other}");
            std::process::exit(2);
        }
    };
    let named = std::env::args().nth(3).map(std::path::PathBuf::from);
    let Some(worker) = named.or_else(|| {
        std::env::current_exe()
            .ok()
            .and_then(|example| Some(example.parent()?.parent()?.join("pdf-sandbox-worker.exe")))
    }) else {
        eprintln!("this example's own path is not readable");
        std::process::exit(2);
    };
    println!("{} as {profile:?}", worker.display());
    let mut confined = Vec::with_capacity(runs);
    let mut open = Vec::with_capacity(runs);
    for _ in 0..runs {
        let asked = Instant::now();
        if let Err(error) = pdf_sandbox::lockdown::run_under(profile, &worker, &[]) {
            eprintln!("the confined worker did not start: {error}");
            std::process::exit(1);
        }
        confined.push(asked.elapsed());
        let asked = Instant::now();
        let ended = Command::new(&worker)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .output();
        if let Err(error) = ended {
            eprintln!("the worker did not start: {error}");
            std::process::exit(1);
        }
        open.push(asked.elapsed());
    }
    let said = |name: &str, times: &mut Vec<Duration>| {
        let cold = times.remove(0);
        times.sort();
        let middle = times.get(times.len() / 2).copied().unwrap_or_default();
        let least = times.first().copied().unwrap_or_default();
        println!(
            "{name}: cold {:.3} ms, warm median {:.3} ms, least {:.3} ms over {} runs",
            cold.as_secs_f64() * 1e3,
            middle.as_secs_f64() * 1e3,
            least.as_secs_f64() * 1e3,
            times.len()
        );
    };
    said("confined", &mut confined);
    said("unconfined", &mut open);
}

#[cfg(not(windows))]
fn main() {
    eprintln!("worker_start measures Windows' layers, and this is not Windows");
}
