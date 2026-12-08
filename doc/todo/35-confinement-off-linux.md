# Confinement on macOS and Windows

Status: **open for Windows; macOS is done (ADR 4521).** The viewer builds and ships on all three
platforms (ADR 0194); what is owed here is the confinement itself on the one that has none. The
printer's worker has its first two layers on Windows behind `quorra-print --confined` (ADRs 5077
to 5081); the viewer's workers have none.
Priority: 35 — capability. Nothing is wrong here; something does not exist.
Corpus: — (this is not a question about any document)
Clauses: none. Principle 3, not the standard.
Code: `crates/print-windows/src/confined/`, `crates/print-windows/src/abi/confine.rs`,
`crates/pdf-sandbox/src/lockdown.rs`, `crates/pdf-sandbox/src/lockdown_linux.rs`,
`crates/pdf-sandbox/src/lockdown_macos.rs`, `crates/pdf-sandbox/src/watch.rs`, `crates/darwin-sandbox`,
`.github/workflows/ci.yml`'s `platforms` and `snapshot` jobs.

**Read [`_image-codecs-and-the-sandbox.md`](_image-codecs-and-the-sandbox.md) first if the
thought is "remove the codecs and the problem goes away".** It does not: all three decoders are
already pure safe Rust with no dependencies and compile on every platform, and the sandbox exists
for resource exhaustion and panic isolation, which are as true off Linux as on it.

## What is true today

`pdf-sandbox` compiles everywhere. On Linux it confines the worker with seccomp-BPF, Landlock and
`RLIMIT_AS`. On macOS the worker enters a Seatbelt profile of `(deny default)` and the process that
started it holds its ceiling by watching its footprint (ADR 4521). On Windows it installs
**nothing** and says so — `Confinement::shortfall` words it, the worker's handshake carries it, and
`quorra` prints it in its first line.

What Windows still gets, and it is not nothing:

- **The worker process**, so a decoder panic costs one image rather than the viewer — release
  builds are `panic = "abort"`, and this is the reason that matters most in practice.
- **The request deadline**, which on Windows is a reader thread and a channel timeout because
  `poll` is POSIX. On a platform with no address-space ceiling this is the *only* bound left on a
  hostile file's decode, which is why it was worth the thread.
- **`decode.rs`'s `MAX_PIXELS` and `MAX_SAMPLES`**, which are a discipline rather than a fact.

What it does not get: a system-call filter, so the worker's filesystem and network are the
process's own; and an address-space ceiling, so a decompression bomb is bounded only by the
machine.

**The printer, on Windows** (RFC 0017 section 4.4's phase 4): `quorra-print --confined` reads,
interprets and writes each document in a worker — the same program — which its broker holds in a
job object (5 GiB of committed memory per process, ended with the broker, ADR 5078) and which
refuses itself win32k and reads the policy back (ADR 5079); every call into the print system is
the broker's (ADR 5077). The report's line names each layer that holds and each that does not, and
always that the file system and the network are open. CI's `print-windows` job tries each layer
(`examples/confinement_probe.rs`) and prints through the worker.

## The printer's worker: what is left, in order

1. **Read CI's "Confine the print worker and print through it" step** on `windows-latest`, which
   runs whatever the fixtures step found (ADR 5086): the
   probe's three verdicts, and whether the runtime win32k policy holds in a process that loaded
   `user32.dll`. If it does not, the worker becomes a program of its own that does not import it.
2. **Make `--confined` the default** once that step passes (ADR 5081), keeping `--unconfined` only
   if a measurement argues for it.
3. **`AppContainer` with no capabilities** — no file system, no network:
   `CreateAppContainerProfile`, `SECURITY_CAPABILITIES` through
   `PROC_THREAD_ATTRIBUTE_SECURITY_CAPABILITIES` in a `CreateProcessW` of the `abi`'s own, the
   worker's executable and `pdf-sandbox`'s decoder granted read and execute for the container's
   SID, the pipes passed by `PROC_THREAD_ATTRIBUTE_HANDLE_LIST`; tested by a worker refused a file
   the test made and a socket to a listener the test opened.
4. **A restricted token** (`CreateRestrictedToken`, `CreateProcessAsUserW`), its own tested step.
5. **The print dialog brokered** (`--choose` with `--confined`, status 9 today): its request and
   answer carried, the page count read by the worker.
6. **The C ABI's worker**: `viewer-ffi`'s job runs in-process; a host names the worker's path.

## What is owed: option 1, per platform

The three ways out are in ADR 0194's context; option 3 was taken. Option 1 is what closes this
file. macOS's half is built (ADR 4521); Windows's is what is left.

**Windows.** A *job object* gives the address-space ceiling (`JOB_OBJECT_LIMIT_PROCESS_MEMORY`),
and AppContainer or `SetProcessMitigationPolicy` gives the rest — no filesystem, no network,
restricted tokens. Both are `windows-sys` calls, and **the thing to settle first is
`#![forbid(unsafe_code)]`**: `landlock`, `seccompiler` and `rustix` each wrap the raw calls safely,
and the Windows equivalents would have to be found or written to the same standard rather than
reached for with an `unsafe` block. That constraint is why this crate builds unconfined on Windows
today rather than half-confined.

**macOS** is built, and ADR 4521 has the measurements: `setrlimit(RLIMIT_AS)` is refused there and
does not bound an allocation, so the ceiling is held from outside; `sandbox_init` in the worker, the
place Linux installs seccomp, carries no filesystem and no network; the App Sandbox's entitlements
attach to a signed bundle and cannot confine a helper started with a pipe.

## What a round taking either owes

- A test that fails on a kernel that should confine and cannot, in the shape
  `a_confined_process_cannot_open_a_file` already has. The four Linux tests are
  `cfg(target_os = "linux")` and each new platform adds its own rather than widening those: the
  question "does the *kernel* refuse this" is asked differently everywhere.
- A `SystemCalls` variant or a wider `Confinement`, so that "confined by a job object" is not
  reported as "confined by seccomp". The vocabulary is deliberately small today because there is
  one mechanism.
- The startup sentence in `quorra` narrows or goes away, and it is the visible half: a person
  running the Windows build is told what this build cannot enforce, and that sentence is a promise
  to keep accurate.
