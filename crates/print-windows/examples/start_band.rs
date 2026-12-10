//! A confined start judged against its machine's band (ADR 5223): CI's `print-windows` job and a
//! run by hand on a named machine give it the machine's name and each warm start's `worker`
//! object from `quorra-print --report json`, and it prints each start's figures, then judges their
//! median figure by figure and exits 1 where any is outside its band (`doc/questions/A2223`,
//! ADR 6190): one slow start on a shared runner does not fail a merge, and two do.
//!
//! ```text
//! start_band MACHINE WORKER-JSON...     from the workspace's root
//! ```
//!
//! A machine with no row in `doc/checks/print-start.toml` is a failure that names the file: a
//! start is not judged against another machine's clock. A row whose bands are `none` is printed
//! and not judged, so its figures are what the band is taken from.
#![expect(
    clippy::print_stdout,
    clippy::print_stderr,
    reason = "a judge whose output is its report"
)]

use std::time::Duration;

use print_windows::confined::StartTimes;
use print_windows::confined::band::{BAND_FILE, judge, median, parse};

fn main() {
    std::process::exit(judged());
}

fn judged() -> i32 {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let Some((machine, starts)) = arguments.split_first() else {
        eprintln!("start_band: MACHINE WORKER-JSON...");
        return 2;
    };
    let rows = match std::fs::read_to_string(BAND_FILE)
        .map_err(|error| error.to_string())
        .and_then(|text| parse(&text).map_err(|error| error.to_string()))
    {
        Ok(rows) => rows,
        Err(error) => {
            eprintln!("start_band: {BAND_FILE}: {error}");
            return 2;
        }
    };
    let Some(row) = rows.iter().find(|row| row.name == *machine) else {
        eprintln!("start_band: {BAND_FILE} has no row for {machine:?}: take one (ADR 5223)");
        return 1;
    };
    let mut read = Vec::with_capacity(starts.len());
    for (number, start) in (1_usize..).zip(starts) {
        let Some(times) = times_of(start) else {
            eprintln!("start_band: start {number}: not a worker object: {start}");
            return 2;
        };
        // Each start is printed against the band as it read, and is not what passes or fails.
        for verdict in judge(row, &times) {
            println!("start {number}: {verdict}");
        }
        read.push(times);
    }
    let Some(middle) = median(&read) else {
        eprintln!("start_band: no start to judge");
        return 2;
    };
    let mut outside = 0_usize;
    for verdict in judge(row, &middle) {
        println!("median of {}: {verdict}", read.len());
        if !verdict.holds() {
            outside = outside.saturating_add(1);
        }
    }
    i32::from(outside != 0)
}

/// A `worker` object's stages, in microseconds as the report writes them.
fn times_of(start: &str) -> Option<StartTimes> {
    let object: serde_json::Value = serde_json::from_str(start).ok()?;
    let micros = |key: &str| object[key].as_u64().map(Duration::from_micros);
    Some(StartTimes {
        profile: micros("profile_us")?,
        created: micros("created_us")?,
        hello: micros("hello_us")?,
    })
}
