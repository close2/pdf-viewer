//! `quorrafs-projected --install` (ADR 6790): the one step this program asks of a Windows before
//! its first projection. The Projected File System is in every Windows 10 1809 and later as the
//! optional feature `Client-ProjFS`, off by default (ADR 5477); the owner's answer A2160 ships the
//! face on it, with turning it on named as a one-time install step.
//!
//! The step is Windows' own `dism.exe /Online /Enable-Feature`, from the system directory and never
//! from `PATH`, as `quorra-print --install` runs Windows' own `icacls` (ADR 5197): no `unsafe`
//! function, and the command an administrator would type. It is idempotent: a Windows that has the
//! feature is told so and nothing is asked of it, which needs no administrator. Turning it on
//! does, and a process without an administrator's full token is refused by name before Windows is
//! asked, since `dism.exe`'s own refusal (its status 740) arrives as a line in the system's
//! language. `/NoRestart` keeps Windows from restarting by itself; whether a restart is needed is
//! `dism.exe`'s status 3010, said in words.

use std::fmt;

/// The feature's name, as Windows' optional-feature tools spell it.
pub(crate) const FEATURE: &str = "Client-ProjFS";

/// The PowerShell line that does the same, for a person who prefers Windows' own tools.
pub(crate) const POWERSHELL: &str =
    "Enable-WindowsOptionalFeature -Online -FeatureName Client-ProjFS";

/// `dism.exe`'s status where the change is made and takes effect at the next restart:
/// `ERROR_SUCCESS_REBOOT_REQUIRED`.
const RESTART_NEEDED: i32 = 3010;

/// `dism.exe`'s status where the process is not elevated: `ERROR_ELEVATION_REQUIRED`.
const ELEVATION_REQUIRED: i32 = 740;

/// What the step found and did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Installed {
    /// The feature was on already; nothing was asked of Windows.
    AlreadyOn,
    /// The feature is on now, and a projection can start without a restart.
    TurnedOn,
    /// The feature is turned on, and Windows loads it at its next restart.
    RestartNeeded,
    /// This process may not change Windows' features.
    NotElevated,
    /// Windows did not turn the feature on, or its tool did not run; the words are why.
    Refused(String),
    /// This build is not for Windows, which alone has the feature.
    NotWindows,
}

impl Installed {
    /// The program's exit status: 0 where a projection can start now, 4 where it can after a
    /// restart, 3 where an administrator is needed, 7 where Windows refused, and 2 on another
    /// system — the numbers `quorra-print --install` gives the same outcomes (ADR 5197).
    pub(crate) fn status(&self) -> u8 {
        match self {
            Self::AlreadyOn | Self::TurnedOn => 0,
            Self::NotWindows => 2,
            Self::NotElevated => 3,
            Self::RestartNeeded => 4,
            Self::Refused(_) => 7,
        }
    }
}

impl fmt::Display for Installed {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::AlreadyOn => write!(
                formatter,
                "install: Windows' Projected File System ({FEATURE}) is on already; nothing was \
                 changed"
            ),
            Self::TurnedOn => write!(
                formatter,
                "install: Windows' Projected File System ({FEATURE}) is turned on, and no restart \
                 is needed"
            ),
            Self::RestartNeeded => write!(
                formatter,
                "install: Windows' Projected File System ({FEATURE}) is turned on, and Windows \
                 loads it at its next restart: restart before the first projection"
            ),
            Self::NotElevated => write!(
                formatter,
                "install: turning on Windows' optional feature {FEATURE} needs an administrator, \
                 and this process does not run as one: open a terminal with \"Run as \
                 administrator\" and run `quorrafs-projected --install` there, or run \
                 `{POWERSHELL}` in an administrator's PowerShell"
            ),
            Self::Refused(why) => write!(
                formatter,
                "install: Windows did not turn on {FEATURE}: {why}"
            ),
            Self::NotWindows => write!(
                formatter,
                "install: the Projected File System is Windows', and this build is not for \
                 Windows: there is nothing to turn on"
            ),
        }
    }
}

/// What `dism.exe` answered: its status, and its words where it failed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Dism {
    /// The process's exit status, or `None` where it ended without one.
    pub(crate) status: Option<i32>,
    /// What it wrote, for a refusal's sentence.
    pub(crate) said: String,
}

/// The step, given its three questions: whether the feature is there, whether this process may
/// change it, and Windows' answer to turning it on — each asked only where the one before it
/// leaves the step undecided.
pub(crate) fn decide(
    available: impl FnOnce() -> bool,
    elevated: impl FnOnce() -> Result<bool, String>,
    enable: impl FnOnce() -> Result<Dism, String>,
) -> Installed {
    if available() {
        return Installed::AlreadyOn;
    }
    match elevated() {
        Ok(true) => {}
        Ok(false) => return Installed::NotElevated,
        Err(why) => {
            return Installed::Refused(format!(
                "whether this process runs as an administrator could not be read: {why}"
            ));
        }
    }
    match enable() {
        Ok(Dism {
            status: Some(0), ..
        }) => Installed::TurnedOn,
        Ok(Dism {
            status: Some(RESTART_NEEDED),
            ..
        }) => Installed::RestartNeeded,
        Ok(Dism {
            status: Some(ELEVATION_REQUIRED),
            ..
        }) => Installed::NotElevated,
        Ok(Dism { status, said }) => Installed::Refused(format!(
            "dism.exe ended with {}: {}",
            status.map_or_else(
                || String::from("no status"),
                |code| format!("status {code}")
            ),
            said.trim()
        )),
        Err(why) => Installed::Refused(why),
    }
}

/// The step on this machine, its sentence on standard output; the status to exit with.
pub(crate) fn install() -> u8 {
    let installed = if cfg!(windows) {
        let outcome = decide(available, elevated, enable);
        // `dism.exe`'s success is its word that the feature is on; a library that still does not
        // load in this process is what a restart is for.
        if outcome == Installed::TurnedOn && !available() {
            Installed::RestartNeeded
        } else {
            outcome
        }
    } else {
        Installed::NotWindows
    };
    println!("{installed}");
    installed.status()
}

/// Whether this Windows has the Projected File System: its library loads, which is the question
/// the projection itself asks first.
fn available() -> bool {
    windows_projection::available().is_ok()
}

/// Whether this process holds an administrator's full token.
fn elevated() -> Result<bool, String> {
    #[cfg(windows)]
    {
        windows_sandbox::token_is_elevated().map_err(|error| error.to_string())
    }
    // Never asked: `install` answers `NotWindows` first.
    #[cfg(not(windows))]
    {
        Err(String::from("this build is not for Windows"))
    }
}

/// Windows' own tool asked to turn the feature on, with its messages in English (`/English`) so
/// that a refusal reads the same on every system, and never restarting by itself.
fn enable() -> Result<Dism, String> {
    let root = std::env::var_os("SystemRoot")
        .ok_or_else(|| "SystemRoot is not set, so Windows' dism.exe cannot be found".to_owned())?;
    let dism = std::path::Path::new(&root)
        .join("System32")
        .join("dism.exe");
    let output = std::process::Command::new(&dism)
        .args([
            "/Online",
            "/English",
            "/Enable-Feature",
            &format!("/FeatureName:{FEATURE}"),
            "/NoRestart",
        ])
        .output()
        .map_err(|error| format!("{} did not run: {error}", dism.display()))?;
    Ok(Dism {
        status: output.status.code(),
        said: format!(
            "{}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        ),
    })
}

#[cfg(test)]
mod tests {
    use super::{Dism, Installed, POWERSHELL, decide};

    fn dism(status: i32) -> Dism {
        Dism {
            status: Some(status),
            said: String::from("Error: 0x800f080c\nFeature name Client-ProjFS is unknown.\n"),
        }
    }

    /// Idempotent: a Windows with the feature is asked nothing else, so no administrator is
    /// needed to be told so.
    #[test]
    fn a_windows_with_the_feature_is_asked_nothing_more() {
        let installed = decide(
            || true,
            || panic!("elevation asked of a Windows with the feature"),
            || panic!("dism.exe run on a Windows with the feature"),
        );
        assert_eq!(installed, Installed::AlreadyOn);
        assert_eq!(installed.status(), 0);
    }

    /// Not elevated: refused by name before Windows is asked, with both ways to do it as one.
    #[test]
    fn a_process_that_is_not_an_administrator_is_refused_and_told_how() {
        let installed = decide(
            || false,
            || Ok(false),
            || panic!("dism.exe run without an administrator"),
        );
        assert_eq!(installed, Installed::NotElevated);
        assert_eq!(installed.status(), 3);
        let said = installed.to_string();
        assert!(said.contains("Run as administrator"), "{said}");
        assert!(said.contains("quorrafs-projected --install"), "{said}");
        assert!(said.contains(POWERSHELL), "{said}");
    }

    /// `dism.exe`'s statuses, read as Windows documents them: 0 done, 3010 done at the next
    /// restart, 740 not elevated, anything else a refusal in its words.
    #[test]
    fn dism_statuses_are_read_as_windows_documents_them() {
        let elevated = || Ok(true);
        assert_eq!(
            decide(|| false, elevated, || Ok(dism(0))),
            Installed::TurnedOn
        );
        let restart = decide(|| false, elevated, || Ok(dism(3010)));
        assert_eq!(restart, Installed::RestartNeeded);
        assert_eq!(restart.status(), 4);
        assert!(restart.to_string().contains("restart"), "{restart}");
        assert_eq!(
            decide(|| false, elevated, || Ok(dism(740))),
            Installed::NotElevated
        );
        let refused = decide(|| false, elevated, || Ok(dism(87)));
        assert_eq!(refused.status(), 7);
        assert!(refused.to_string().contains("status 87"), "{refused}");
        assert!(refused.to_string().contains("is unknown"), "{refused}");
    }

    /// The token's read-back agrees with Windows' own `whoami`: a process is elevated exactly where
    /// its mandatory label is High (`S-1-16-12288`) or System (`S-1-16-16384`). Run elevated and
    /// from `runas /trustlevel:0x20000`, it is asked both answers.
    #[cfg(windows)]
    #[test]
    fn the_elevation_read_agrees_with_whoami() {
        let root = std::env::var_os("SystemRoot").expect("SystemRoot");
        let whoami = std::path::Path::new(&root)
            .join("System32")
            .join("whoami.exe");
        let groups = std::process::Command::new(whoami)
            .args(["/groups", "/fo", "csv"])
            .output()
            .expect("whoami runs");
        let groups = String::from_utf8_lossy(&groups.stdout);
        let high = groups.contains("S-1-16-12288") || groups.contains("S-1-16-16384");
        assert_eq!(super::elevated(), Ok(high), "{groups}");
    }
}
