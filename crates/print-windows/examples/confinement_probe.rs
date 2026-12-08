//! What holds a confined print worker on Windows, each layer tried by a worker that does what the
//! layer exists to refuse (RFC 0017 section 4.4, ADRs 5078, 5079 and 5157). CI's `print-windows`
//! job runs it on `windows-latest`; it exits 1 naming every layer that did not hold.
//!
//! ```text
//! confinement_probe            the broker: starts each probe as a worker and reads its report
//! confinement_worker PROBE     a worker, its own program (started by the broker, never by hand)
//! ```
//!
//! The worker is a program of its own, as `quorra-print-worker` is, because a process created with
//! win32k refused cannot start with `user32.dll` among its imports, and this program's broker half
//! imports it through the crate's print system.
//!
//! - `memory`: in a job object of 256 MiB, a worker asks for 512 MiB of committed memory, and is
//!   refused; then for 16 MiB, written, and is given it.
//! - `device`: created with win32k refused, a worker asks GDI for a device context on "Microsoft
//!   Print to PDF" (`CreateDCW`, looked up at run time by the crate's `opens_device_context`), and
//!   is refused by name.
//! - `device-control`: the same worker without the policy, which is given one — so the refusal
//!   above is the policy's and not the queue's.
//!
//! - `file` and `socket`: in an `AppContainer` with no capability (ADR 5159), a worker reads a file
//!   the broker wrote in this user's temporary directory, and connects to a listener the broker
//!   opened on the loopback address; each is refused by name. `file-control` and
//!   `socket-control` are the same workers in no container, which are given both.
#![expect(
    clippy::print_stdout,
    clippy::print_stderr,
    reason = "a probe whose output is its report"
)]

use std::process::Command;

use print_windows::confined::{APP_CONTAINER, Confined, Finished, Start, Win32kAtStart};

/// The job object's ceiling the memory probe runs under.
const CEILING: u64 = 256 << 20;

fn main() {
    std::process::exit(broker());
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
        ("file", "file refused"),
        ("file-control", "file given"),
        ("socket", "socket refused"),
        ("socket-control", "socket given"),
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
    let program = std::env::current_exe()
        .map_err(|error| error.to_string())?
        .with_file_name(format!(
            "confinement_worker{}",
            std::env::consts::EXE_SUFFIX
        ));
    let win32k = if probe == "device-control" {
        Win32kAtStart::Open
    } else {
        Win32kAtStart::Refused
    };
    // The file and socket probes and their controls differ only in the container; the others
    // run in none, so that their layer is the one they read.
    let container = matches!(probe, "file" | "socket").then_some(APP_CONTAINER);
    let mut command = Command::new(program);
    command.arg(probe);
    // Kept alive until the worker has reported: the file it reads and the listener it reaches.
    let file = std::env::temp_dir().join("quorra-confinement-probe.txt");
    let listener = std::net::TcpListener::bind("127.0.0.1:0").map_err(|error| error.to_string())?;
    if probe.starts_with("file") {
        std::fs::write(&file, b"the broker's file").map_err(|error| error.to_string())?;
        command.arg(&file);
    } else if probe.starts_with("socket") {
        command.arg(
            listener
                .local_addr()
                .map_err(|error| error.to_string())?
                .to_string(),
        );
    }
    let worker = Confined::start(&mut command, CEILING, win32k, container)
        .map_err(|error| error.to_string())?;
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
