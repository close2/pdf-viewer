//! The machine a window's launch is measured on: a display of the harness's own, the cores a
//! launch is pinned to, and the load it is judged under.
//!
//! Its own file so that every window harness takes the same three, rather than a copy each:
//! `toolkit_launch` for `quorra-gtk` and `quorra-qt`, and `viewer-ui`'s `tests/window_stages.rs`
//! for `quorra`'s own window (ADR 6238). Each includes it by path beside `x_lock.rs`.

use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use super::x_lock;

/// An `Xvfb` this harness started, on a display nobody else holds, stopped when dropped.
#[derive(Debug)]
pub(crate) struct Display {
    server: Child,
    /// The display's name, as `DISPLAY` spells it.
    pub(crate) name: String,
    number: u32,
}

impl Display {
    /// Starts a server on the first display number from 160 whose lock file is absent or a gone
    /// server's of this user (`x_lock::free`, ADR 2317), and keeps it only once the lock names
    /// this server's own pid (trap 181).
    pub(crate) fn start() -> Result<Self, String> {
        for number in 160..260_u32 {
            if !x_lock::free(number) {
                continue;
            }
            let lock = x_lock::lock(number);
            let name = format!(":{number}");
            let server = Command::new("Xvfb")
                .args([
                    name.as_str(),
                    "-screen",
                    "0",
                    "1400x1100x24",
                    "-nolisten",
                    "tcp",
                ])
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
                .map_err(|error| {
                    format!("Xvfb would not start ({error}); this gate needs it installed")
                })?;
            let mut display = Self {
                server,
                name,
                number,
            };
            let began = Instant::now();
            while began.elapsed() < Duration::from_secs(5) {
                if let Ok(held) = std::fs::read_to_string(&lock) {
                    if held.trim().parse::<u32>().ok() == Some(display.server.id()) {
                        return Ok(display);
                    }
                    // Another server took the number between the look and the start.
                    if !held.trim().is_empty() {
                        break;
                    }
                }
                if display.server.try_wait().ok().flatten().is_some() {
                    break;
                }
                std::thread::sleep(Duration::from_millis(5));
            }
            display.stop();
        }
        Err("no display from :160 to :259 could be taken".to_owned())
    }

    /// Stops the server with `TERM`, so that it removes its lock and socket (ADR 2317); a server
    /// that has already gone has nothing left to stop.
    fn stop(&mut self) {
        x_lock::stop(&mut self.server, self.number);
    }
}

impl Drop for Display {
    fn drop(&mut self) {
        self.stop();
    }
}

/// The CPUs this machine runs fastest on, as `taskset -c` spells them, where it has two classes
/// of them and `taskset` is installed — `launch_path`'s `the_performance_cores`, for its reason.
pub(crate) fn the_performance_cores() -> Option<String> {
    let mut speeds: Vec<(usize, u64)> = Vec::new();
    for cpu in 0..1024_usize {
        let path = format!("/sys/devices/system/cpu/cpu{cpu}/cpufreq/cpuinfo_max_freq");
        let Ok(text) = std::fs::read_to_string(&path) else {
            break;
        };
        speeds.push((cpu, text.trim().parse().ok()?));
    }
    let fastest = speeds.iter().map(|&(_, speed)| speed).max()?;
    if speeds.iter().all(|&(_, speed)| speed == fastest) {
        return None;
    }
    Command::new("taskset")
        .arg("--version")
        .output()
        .ok()
        .filter(|output| output.status.success())?;
    let cores: Vec<String> = speeds
        .iter()
        .filter(|&&(_, speed)| speed == fastest)
        .map(|&(cpu, _)| cpu.to_string())
        .collect();
    Some(cores.join(","))
}

/// One runnable task per physical core — `launch_path`'s load ceiling, for its reason.
pub(crate) fn the_load_ceiling() -> f64 {
    let mut seen = std::collections::BTreeSet::new();
    for cpu in 0..1024_usize {
        let topology = format!("/sys/devices/system/cpu/cpu{cpu}/topology");
        let (Ok(core), Ok(package)) = (
            std::fs::read_to_string(format!("{topology}/core_id")),
            std::fs::read_to_string(format!("{topology}/physical_package_id")),
        ) else {
            break;
        };
        seen.insert((package.trim().to_owned(), core.trim().to_owned()));
    }
    u32::try_from(seen.len())
        .ok()
        .filter(|&cores| cores > 0)
        .map_or(f64::INFINITY, f64::from)
}

/// The one-minute load average, or infinity where the kernel does not say — which declines.
pub(crate) fn load() -> f64 {
    std::fs::read_to_string("/proc/loadavg")
        .ok()
        .and_then(|text| text.split_whitespace().next()?.parse().ok())
        .unwrap_or(f64::INFINITY)
}
