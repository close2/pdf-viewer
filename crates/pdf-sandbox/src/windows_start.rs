//! A Windows worker started under `windows-sandbox`'s layers (ADR 5285), and the process it
//! gives back.
//!
//! The layers are the print worker's (ADRs 5078, 5157, 5159, 5221): the worker is created
//! suspended with win32k's system calls refused, in the `AppContainer` [`CONTAINER`] with no
//! capability, under a restricted token made one with the container's, and held in a job object
//! whose committed-memory ceiling is its profile's before its first instruction runs. The container
//! is asked for only where the program's own access-control list lets a container read and execute
//! it (ADR 5197): a program it may not run fails to start, so a worker beside a program nobody
//! granted starts without it, and its greeting says so — the shortfall a host prints, never a
//! decode that fails for a reason no sentence names.
//!
//! A process that is itself in a container can start no worker: it may make no pipe, the standard
//! library's and `CreatePipe`'s being named pipes. The print worker, the one such process, decodes
//! in itself instead (ADR 5289).
//!
//! What a layer did is never assumed here: the worker reads each back from inside
//! (`crate::lockdown_windows`) and greets with what the system answered.

use std::ffi::OsStr;
use std::io::{PipeReader, PipeWriter, Read as _};
use std::os::windows::io::OwnedHandle;
use std::os::windows::process::ExitStatusExt as _;
use std::path::Path;
use std::process::{Command, ExitStatus};
use std::sync::mpsc::Receiver;

use crate::SandboxError;
use crate::lockdown::Profile;

/// The `AppContainer` every decoder worker runs in: one profile, made once and found after (ADR
/// 5198), and the name a folder's grant may name instead of `ALL APPLICATION PACKAGES`.
pub const CONTAINER: &str = "quorra-sandbox-worker";

/// A started worker: its process, the job object that holds it, and its identifier.
#[derive(Debug)]
pub(crate) struct Child {
    process: OwnedHandle,
    /// Held for its handle: the job is made to end every process in it when the last one closes,
    /// so a worker never outlives the connection that started it.
    _job: windows_sandbox::Job,
    id: u32,
}

impl Child {
    /// The worker's process identifier.
    pub(crate) fn id(&self) -> u32 {
        self.id
    }

    /// Ends the worker and waits for it; a worker already ended is waited for alone.
    pub(crate) fn kill(&mut self) -> std::io::Result<()> {
        windows_sandbox::exit(&self.process, true)
            .map(|_code| ())
            .map_err(std::io::Error::other)
    }

    /// Waits for the worker to end, and its exit code as a status.
    pub(crate) fn wait(&mut self) -> std::io::Result<ExitStatus> {
        windows_sandbox::exit(&self.process, false)
            .map(ExitStatus::from_raw)
            .map_err(std::io::Error::other)
    }

    /// Its exit code as a status where it has ended, `None` where it runs.
    pub(crate) fn try_wait(&mut self) -> std::io::Result<Option<ExitStatus>> {
        windows_sandbox::exited(&self.process)
            .map(|code| code.map(ExitStatus::from_raw))
            .map_err(std::io::Error::other)
    }
}

/// A worker's process with its standard input and output; its standard error is copied to this
/// process's on a thread of its own, so that a worker that dies says so where the operator can see
/// it, as the inherited descriptor does on unix.
pub(crate) struct Started {
    /// The process.
    pub(crate) child: Child,
    /// Its standard input.
    pub(crate) input: PipeWriter,
    /// Its standard output.
    pub(crate) output: PipeReader,
}

/// Starts `program` with `arguments` under every layer it can be given, its job's ceiling
/// `ceiling` bytes.
///
/// # Errors
///
/// [`SandboxError::Spawn`] naming the call that refused, where the process was not created or was
/// not held — in the second case it was ended before its first instruction.
pub(crate) fn start(
    program: &Path,
    arguments: &[&OsStr],
    ceiling: u64,
) -> Result<Started, SandboxError> {
    let container = container_may_run(program).then_some(CONTAINER);
    let windows_sandbox::Started {
        process,
        job,
        input,
        output,
        mut errors,
        profile: _,
    } = windows_sandbox::start(
        program.as_os_str(),
        arguments,
        ceiling,
        windows_sandbox::Layers {
            refuse_win32k: true,
            restrict_token: true,
            container,
        },
    )
    .map_err(|refused| {
        SandboxError::Spawn(std::io::Error::other(match refused {
            windows_sandbox::NotStarted::Created(error) => {
                format!("the worker was not created: {error}")
            }
            windows_sandbox::NotStarted::Held(error) => {
                format!("the worker was not held in its job object, and was ended: {error}")
            }
        }))
    })?;
    let id = windows_sandbox::process_id(&process);
    std::thread::Builder::new()
        .name("pdf-sandbox-errors".to_owned())
        .spawn(move || {
            // The copy ends when the worker's end closes, with the worker; a failed write to this
            // process's own standard error has nowhere better to be said.
            let _ = std::io::copy(&mut errors, &mut std::io::stderr());
        })
        .map_err(SandboxError::Spawn)?;
    Ok(Started {
        child: Child {
            process,
            _job: job,
            id,
        },
        input,
        output,
    })
}

/// Starts the decoder worker `program` with the arguments `command` was given (ADR 5285): its
/// profile's ceiling, or the one `whole`'s sample budget states (ADR 1333), for its job object.
///
/// # Errors
///
/// As [`start`].
pub(crate) fn start_worker(
    program: &Path,
    command: &Command,
    whole: Option<u64>,
) -> Result<Started, SandboxError> {
    let arguments: Vec<&OsStr> = command.get_args().collect();
    let ceiling = crate::lockdown::ceiling(
        Profile::Decoder,
        whole.map(crate::decode::address_space_for),
    );
    start(program, &arguments, ceiling)
}

/// The worker's output, read on a thread that owns it and delivered through a channel, because a
/// read has to be interruptible and only a channel's own timeout can interrupt one here: an empty
/// chunk is the end of the output, and an error ends the thread.
///
/// # Errors
///
/// [`SandboxError::Spawn`] where the thread was not started.
pub(crate) fn read_on_a_thread(
    mut output: PipeReader,
) -> Result<Receiver<std::io::Result<Vec<u8>>>, SandboxError> {
    let (sender, receiver) = std::sync::mpsc::channel();
    std::thread::Builder::new()
        .name("pdf-sandbox-reader".to_owned())
        .spawn(move || {
            let mut chunk = vec![0u8; 64 * 1024];
            loop {
                match output.read(&mut chunk) {
                    Ok(0) => {
                        let _ = sender.send(Ok(Vec::new()));
                        return;
                    }
                    Ok(count) => {
                        let Some(read) = chunk.get(..count) else {
                            return;
                        };
                        if sender.send(Ok(read.to_vec())).is_err() {
                            return;
                        }
                    }
                    Err(error) if error.kind() == std::io::ErrorKind::Interrupted => {}
                    Err(error) => {
                        let _ = sender.send(Err(error));
                        return;
                    }
                }
            }
        })
        .map_err(SandboxError::Spawn)?;
    Ok(receiver)
}

/// Runs `program` with `arguments` as a decoder worker is run — every layer it can be given, the
/// decoder's ceiling — with nothing on its standard input, and answers its exit code.
///
/// For a test that asks whether a layer refuses what it exists to refuse, in the shape of the unix
/// probes, which confine themselves: on Windows only the starter can lay the layers on, so the
/// probe is started by the function a worker is (ADR 5285).
///
/// # Errors
///
/// As the worker's start, and [`SandboxError::Connection`] where its output or its exit could not
/// be read.
pub fn run_as_a_worker(program: &Path, arguments: &[&OsStr]) -> Result<u32, SandboxError> {
    let Started {
        mut child,
        input,
        mut output,
    } = start(
        program,
        arguments,
        crate::lockdown::ceiling(Profile::Decoder, None),
    )?;
    drop(input);
    std::io::copy(&mut output, &mut std::io::sink()).map_err(SandboxError::Connection)?;
    let status = child.wait().map_err(SandboxError::Connection)?;
    // The code as the system wrote it, a `NTSTATUS` past `i32::MAX` included.
    Ok(status.code().map_or(u32::MAX, i32::cast_unsigned))
}

/// Whether [`CONTAINER`] may run `program`, by the program's own access-control list (ADR 5197); a
/// list that cannot be read is a container that is not asked for.
fn container_may_run(program: &Path) -> bool {
    windows_sandbox::container_may_run(program.as_os_str(), CONTAINER).unwrap_or(false)
}
