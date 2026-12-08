//! `quorra-print --install` (ADR 5197): the one step an unpacked copy of this program takes before
//! its first confined print. Windows starts the worker in an `AppContainer`, which may run only a
//! program that `ALL APPLICATION PACKAGES` may read and execute
//! (<https://learn.microsoft.com/windows/win32/secauthz/appcontainer-isolation>); a folder under
//! Program Files grants that already, and one a person unzipped into their own profile does not.
//! This grants it on the folder that holds this program, inherited by every file in it, and reads
//! the grant back with the check the broker makes before every confined start.
//!
//! The grant is made by Windows' own `icacls`, from the system directory and never from `PATH`,
//! with the arguments CI's confinement step has used since ADR 5159: the folder is the reader's own
//! (they unpacked it), so no elevation is asked for, and nothing outside the folder is changed.

use print_windows::confined::{ANY_PACKAGE, APP_CONTAINER, WORKER_PROGRAM, container_may_run};
use print_windows::job::Status;

/// The grant made and read back, each step said on standard output; the status is 0 where the
/// worker may be started, 7 where the grant was not made or does not read back, and 2 on a system
/// with no `AppContainer` to grant anything to.
pub(crate) fn install() -> Status {
    if !cfg!(windows) {
        println!(
            "install: an AppContainer is Windows', and this build is not for Windows: there is \
             nothing to grant"
        );
        return Status::Usage;
    }
    match granted() {
        Ok(lines) => {
            for line in lines {
                println!("{line}");
            }
            Status::Printed
        }
        Err(why) => {
            println!("install: {why}");
            Status::Unsent
        }
    }
}

/// The grant made on this program's folder and the worker's read back.
fn granted() -> Result<Vec<String>, String> {
    let own = std::env::current_exe()
        .map_err(|error| format!("this program's own path is not known: {error}"))?;
    let folder = own
        .parent()
        .ok_or_else(|| format!("{} has no folder", own.display()))?;
    let root = std::env::var_os("SystemRoot")
        .ok_or_else(|| "SystemRoot is not set, so Windows' icacls cannot be found".to_owned())?;
    let icacls = std::path::Path::new(&root)
        .join("System32")
        .join("icacls.exe");
    // `(OI)(CI)` makes the entry inherited by the files and folders inside, the ones there now
    // included, so a worker replaced by a later unpacking is granted too; `(RX)` is read and execute.
    let output = std::process::Command::new(&icacls)
        .arg(folder)
        .arg("/grant")
        .arg(format!("*{ANY_PACKAGE}:(OI)(CI)(RX)"))
        .output()
        .map_err(|error| format!("{} did not run: {error}", icacls.display()))?;
    if !output.status.success() {
        return Err(format!(
            "{} refused the grant on {} ({}): {}",
            icacls.display(),
            folder.display(),
            output.status,
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    let worker = own.with_file_name(format!("{WORKER_PROGRAM}{}", std::env::consts::EXE_SUFFIX));
    match container_may_run(&worker, APP_CONTAINER) {
        Ok(true) => Ok(vec![
            format!(
                "install: ALL APPLICATION PACKAGES ({ANY_PACKAGE}) is granted read and execute on {}",
                folder.display()
            ),
            format!(
                "install: the AppContainer {APP_CONTAINER} may run {}",
                worker.display()
            ),
        ]),
        Ok(false) => Err(format!(
            "the grant was made, and {} still does not grant the AppContainer read and execute \
             (an entry on the file itself denies it, or the file does not inherit)",
            worker.display()
        )),
        Err(error) => Err(format!(
            "the grant was made, and {} cannot be read back: {error}",
            worker.display()
        )),
    }
}
