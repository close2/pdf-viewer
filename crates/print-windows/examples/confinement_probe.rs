//! What holds a confined print worker on Windows, each layer tried by a worker that does what the
//! layer exists to refuse (RFC 0017 section 4.4, ADRs 5078 and 5079). CI's `print-windows` job runs
//! it on `windows-latest`; it exits 1 naming every layer that did not hold.
//!
//! ```text
//! confinement_probe            the broker: starts each probe as a worker and reads its report
//! confinement_probe PROBE      a worker (started by the broker, never by hand)
//! ```
//!
//! - `memory`: in a job object of 256 MiB, a worker asks for 512 MiB of committed memory, and is
//!   refused; then for 16 MiB, written, and is given it.
//! - `device`: with win32k refused, a worker asks GDI for a device context on "Microsoft Print to
//!   PDF" (`CreateDCW`, through the crate's `takes_png`), and is refused.
//! - `device-control`: the same worker without the policy, which is given one — so the refusal
//!   above is the policy's and not the queue's.
//!
//! The file system and the network are not probed: no layer built yet closes them, and the worker's
//! report says so (`doc/todo/35`).
#![expect(
    clippy::print_stdout,
    clippy::print_stderr,
    reason = "a probe whose output is its report"
)]

use std::process::Command;

use print_windows::confined::{Brokered, Confined, Finished, Start, Win32k, finish};

/// The job object's ceiling the memory probe runs under.
const CEILING: u64 = 256 << 20;

/// The queue every Windows install carries.
const QUEUE: &str = "Microsoft Print to PDF";

fn main() {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    match arguments.first() {
        Some(probe) => std::process::exit(worker(probe)),
        None => std::process::exit(broker()),
    }
}

/// Each probe started as a worker, its report printed, and each expectation checked.
fn broker() -> i32 {
    if !cfg!(windows) {
        println!("not Windows: no job object and no win32k policy to probe");
        return 0;
    }
    let mut failed = Vec::new();
    for (probe, expected) in [
        ("memory", "512 MiB refused; 16 MiB given"),
        ("device", "device context refused"),
        ("device-control", "device context given"),
    ] {
        let said = match probed(probe) {
            Ok(said) => said,
            Err(error) => {
                println!("{probe}: the worker did not report: {error}");
                failed.push(probe);
                continue;
            }
        };
        for line in &said.lines {
            println!("{probe}: {line}");
        }
        let held = said.lines.iter().any(|line| line == expected);
        println!("{probe}: {}", if held { "held" } else { "DID NOT HOLD" });
        if !held {
            failed.push(probe);
        }
    }
    if failed.is_empty() {
        0
    } else {
        eprintln!("confinement_probe: did not hold: {}", failed.join(", "));
        1
    }
}

/// One probe's worker, started and held as `quorra-print --confined` holds its own.
fn probed(probe: &str) -> Result<Finished, String> {
    let program = std::env::current_exe().map_err(|error| error.to_string())?;
    let worker =
        Confined::start(Command::new(program).arg(probe), CEILING).map_err(|e| e.to_string())?;
    let confinement = worker.installed().sentence();
    println!("{probe}: {confinement}");
    let start = Start {
        path: String::new(),
        name: probe.to_owned(),
        arguments: Vec::new(),
        password: None,
        confinement,
    };
    worker
        .serve(&start, b"", &mut print_windows::system::ThisProcess)
        .map_err(|error| error.to_string())
}

/// A worker: the policy entered where the probe asks for it, the probe tried, its outcome reported.
fn worker(probe: &str) -> i32 {
    let win32k = if probe == "device-control" {
        Win32k::NotRefused("the control probe does not ask for the policy".to_owned())
    } else {
        Win32k::lock_down()
    };
    let Ok((_broker, _start, _document)) = Brokered::greet(
        Box::new(std::io::stdin()),
        Box::new(std::io::stdout()),
        &win32k,
    ) else {
        return 2;
    };
    let mut lines = vec![format!("win32k: {win32k:?}")];
    match probe {
        "memory" => {
            let large = Vec::<u8>::new().try_reserve_exact(512 << 20);
            lines.push(format!("512 MiB: {large:?}"));
            let mut small = Vec::<u8>::new();
            let given = small.try_reserve_exact(16 << 20).is_ok();
            if given {
                small.resize(16 << 20, 1);
            }
            lines.push(format!("16 MiB: given {given}"));
            if large.is_err() && given && small.iter().all(|&byte| byte == 1) {
                lines.push("512 MiB refused; 16 MiB given".to_owned());
            }
        }
        "device" | "device-control" => {
            let answer = print_job::gdi::png_sample()
                .map_err(|error| error.to_string())
                .and_then(|sample| {
                    print_windows::takes_png(QUEUE, &sample).map_err(|error| error.to_string())
                });
            lines.push(format!("CreateDCW on {QUEUE}: {answer:?}"));
            lines.push(
                if answer.is_ok() {
                    "device context given"
                } else {
                    "device context refused"
                }
                .to_owned(),
            );
        }
        other => lines.push(format!("no probe is named {other:?}")),
    }
    let finished = Finished {
        lines,
        status: 0,
        report: serde_json::Value::Null,
        package: None,
    };
    match finish(&mut std::io::stdout(), &finished) {
        Ok(()) => 0,
        Err(_) => 2,
    }
}
