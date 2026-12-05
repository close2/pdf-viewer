//! How many physical cores this process may run on: the clock gates' load ceiling (ADR 3959).
//!
//! ADR 0916 puts the ceiling at one runnable task per physical core, because above it a fresh
//! child can no longer be given a core of its own. **The cores counted are the ones this process
//! may run on, not the ones the kernel lists.** The server VM lists 48 CPUs, each its own core, and
//! this user's slice runs on 32 of them; counting all 48 put the ceiling half again above the CPUs
//! a child could be scheduled on, and the launch gate declined no figure for load in a week of
//! trains (review 2346, Q02). So the CPUs are the ones `/proc/self/status`'s `Cpus_allowed_list`
//! names — the affinity mask, which a cgroup's `cpuset` and a `taskset` both narrow — and a core is
//! counted once however many of its hardware threads are in the set. A cgroup's `cpu.max` quota
//! narrows it once more: [`std::thread::available_parallelism`] reads both, and the smaller of the
//! two counts is the one a child meets.
//!
//! Included by `#[path]` from `crates/viewer-ui/tests/launch_path.rs` and
//! `crates/render-raster/tests/turn_path.rs`.

use std::collections::BTreeSet;

/// The physical cores among the CPUs this process may run on, no more than
/// [`std::thread::available_parallelism`], or `None` where neither can be read.
pub(crate) fn this_process_may_run_on() -> Option<usize> {
    let parallelism = std::thread::available_parallelism()
        .ok()
        .map(std::num::NonZeroUsize::get);
    match (cores_in_the_affinity_mask(), parallelism) {
        (Some(cores), Some(cpus)) => Some(cores.min(cpus)),
        (cores, cpus) => cores.or(cpus),
    }
}

/// The physical cores among the CPUs `Cpus_allowed_list` names, or `None` where it is unread.
fn cores_in_the_affinity_mask() -> Option<usize> {
    let allowed = std::fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|status| {
            status
                .lines()
                .find_map(|line| line.strip_prefix("Cpus_allowed_list:"))
                .and_then(|list| cpu_list(list.trim()))
        })?;
    let mut cores = BTreeSet::new();
    for cpu in allowed {
        let topology = format!("/sys/devices/system/cpu/cpu{cpu}/topology");
        let (Ok(core), Ok(package)) = (
            std::fs::read_to_string(format!("{topology}/core_id")),
            std::fs::read_to_string(format!("{topology}/physical_package_id")),
        ) else {
            // A CPU in the set whose placement is unread is counted as a core of its own, which
            // can only raise the ceiling to the CPU count and never past it.
            cores.insert((format!("cpu{cpu}"), String::new()));
            continue;
        };
        cores.insert((package.trim().to_owned(), core.trim().to_owned()));
    }
    (!cores.is_empty()).then_some(cores.len())
}

/// The CPUs a kernel CPU list names — `0-31`, `0,2,4-7` — or `None` where it is not one.
pub(crate) fn cpu_list(list: &str) -> Option<Vec<usize>> {
    let mut cpus = Vec::new();
    for piece in list
        .split(',')
        .map(str::trim)
        .filter(|piece| !piece.is_empty())
    {
        match piece.split_once('-') {
            Some((low, high)) => {
                let (low, high) = (low.parse::<usize>().ok()?, high.parse::<usize>().ok()?);
                if high < low {
                    return None;
                }
                cpus.extend(low..=high);
            }
            None => cpus.push(piece.parse().ok()?),
        }
    }
    (!cpus.is_empty()).then_some(cpus)
}

#[cfg(test)]
mod tests {
    use super::cpu_list;

    /// The list shapes the kernel writes: ranges, singles, and the two mixed.
    #[test]
    fn a_cpu_list_reads_ranges_and_singles() {
        assert_eq!(cpu_list("0-3"), Some(vec![0, 1, 2, 3]));
        assert_eq!(cpu_list("0,2,4-5"), Some(vec![0, 2, 4, 5]));
        assert_eq!(cpu_list("7"), Some(vec![7]));
        assert_eq!(cpu_list(""), None);
        assert_eq!(cpu_list("3-1"), None);
        assert_eq!(cpu_list("a"), None);
    }

    /// **The ceiling is no more than the CPUs this process may run on** (review 2346, Q02): a
    /// core count past the affinity mask is a ceiling a child cannot be scheduled under.
    #[test]
    #[cfg(target_os = "linux")]
    fn the_cores_counted_are_no_more_than_the_cpus_this_process_may_run_on() {
        // Imported here and not beside `cpu_list`: the test is Linux's alone, and an import the
        // other platforms never use is an unused import there.
        use super::this_process_may_run_on;

        let cores = this_process_may_run_on().expect("a Linux process can read its own CPUs");
        let cpus = std::thread::available_parallelism().map_or(usize::MAX, usize::from);
        assert!(
            cores <= cpus,
            "{cores} cores counted on a process that may run on {cpus} CPUs"
        );
    }
}
