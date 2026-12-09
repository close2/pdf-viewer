//! How long a decoder worker's start costs with Windows' layers and without them (ADR 5285).
//!
//! Each run starts `pdf-sandbox-worker` beside this example's directory, gives it nothing on its
//! standard input and waits for its end: created, confined, greeted and gone, which is the start a
//! page's first image pays before its decode. The confined start is
//! `pdf_sandbox::lockdown::run_as_a_worker`, the start the crate gives its own worker; the other is
//! an ordinary process. Interleaved, so that a machine's drift reaches both alike; the first of
//! each is a cold start and is printed apart.
//!
//! `cargo run --release -p pdf-sandbox --example worker_start -- [runs]`; Windows only.

#[cfg(windows)]
fn main() {
    use std::process::{Command, Stdio};
    use std::time::{Duration, Instant};

    let runs: usize = std::env::args()
        .nth(1)
        .and_then(|runs| runs.parse().ok())
        .unwrap_or(21)
        .max(2);
    let Some(worker) = std::env::current_exe()
        .ok()
        .and_then(|example| Some(example.parent()?.parent()?.join("pdf-sandbox-worker.exe")))
    else {
        eprintln!("this example's own path is not readable");
        std::process::exit(2);
    };
    let mut confined = Vec::with_capacity(runs);
    let mut open = Vec::with_capacity(runs);
    for _ in 0..runs {
        let asked = Instant::now();
        if let Err(error) = pdf_sandbox::lockdown::run_as_a_worker(&worker, &[]) {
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
