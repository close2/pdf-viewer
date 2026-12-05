# 4585 — The print job is a library of steps, and what each step finds is returned typed

Session 2544. Status: **accepted**. RFC 0017 section 4.1 asked for "a tool (probably both a library
and an exe)" (A1762); until now the job (`prepare`, `deliver`) lived in the `quorra-print` binary,
where neither `viewer-ffi` nor a .NET host could reach it (record 2542's left item 1).

## Decision

1. **`print_windows::job::PrintJob` is the job**, moved whole from `src/bin/quorra-print/job.rs`
   into `src/job/`; the binary reads its command line and its files, sets the job, calls `run`,
   prints `report()`, and writes the package under `--dry-run`. Its statuses, its report lines and
   its integration tests are unchanged, and pass unchanged.
2. **The shape is a sequence of steps on one owned value**, not one function of an options
   struct: `open`, one setter per setting, `choose_printer` (the system's dialog), `prepare`,
   `answer`, `deliver`, and `run` for every step not yet taken. RFC 0017 section 4.1's C sequence
   is the same steps, so the C ABI is a shim over each, and a host with its own window can stop
   between them — above all between `prepare` and `answer`, which is where the job's one question
   is. A single `run(Options) -> Outcome` would have had to call `TaskDialog` itself, and a host
   that puts the question in its own window could not have used it.
3. **The library reads the document, in a module that forbids `unsafe`.** RFC 0017 section 4.1
   said "no PDF byte crosses into `print-windows`"; the property that sentence protects is that no
   PDF byte reaches a function that may hold an `unsafe` operation, and that still holds: `job/`
   carries `#![forbid(unsafe_code)]`, and `tests/unsafe_position.rs` now asserts both that and that
   no module but `job/` and the binary names `viewer_core`, `pdf_model`, `pdf_syntax` or
   `pdf_render`. The `abi` module's signatures take package bytes, a ticket and names, as before.
   The alternative — a fourth crate for the job — was rejected: the job's every Windows call is
   this crate's, and a crate whose only content is the order of another crate's calls is a
   boundary with nothing on one side.
4. **What a step finds is returned typed and also said.** `losses()` is every `Loss` the job's
   one decision weighed; `restrictions()` each Table 22 note with its `Treatment` (`Warned`,
   `Asked`, `Refused`); `question()` the `Question` as data (`restrictions`, `losses`,
   `headline()`, `detail()`), not as a window; `status()` RFC 0017 section 4.2's `Status`, now the
   library's; `stage()` a `Stage` a host polls. The report's lines are kept beside them because
   they are the executable's output and the job's audit trail; a host reads the typed values.
5. **A stop is part of the job, not only an error.** Each step returns `Result<_, Stop>`, and the
   stop is also recorded — the report's last line, the status, `Stage::Stopped` — and answered
   again by every later step. A document that does not open is a job stopped at status 3, so the
   C caller reads why through the same report as every other job (ADR 0247: a document that will
   not open is a fact about the file, not a status of the call). A step out of order is status 2.
6. **Who has a person to ask is a setting** (`set_interactive`), besides the dialog: a job chosen
   in `PrintDlgEx` has one, and so does a host with a window. Without one the job is silent, and
   `ask` refuses as ADR 4337 point 5 has it. `run` puts a waiting question as the system's
   `TaskDialog` (ADR 4542); a host that asks in its own window calls `prepare` and `answer`.
7. **The wait stays inside `deliver`** (`set_wait`), not a separate step: ADR 4543's status sink
   listens during the spool, and the job number it reports exists only for a job followed from
   the moment it is added.
8. **`--dry-run` is `Output::Package`**: no queue is read, nothing is spooled, and the caller takes
   `package()`. The library opens no path, as `viewer-ffi` opens none; the binary writes the file.
9. The Table 22 policy is set on the viewer when the job is prepared rather than before the
   document opens: `Command::Restrict`'s window scope reaches open documents (`viewer.rs`), and
   the viewer asks bits 3 and 12 at `Printing::Start`, so the order is the setters' and nothing
   the viewer decides moves.

## Consequences

- `viewer-ffi` depends on `print-windows` (ADR 4586), and so on Microsoft's `windows` crate on
  Windows alone.
- `--choose` in the binary is `choose_printer()` before `run()`; the order of its report lines is
  as before (document, queue, dialog, plan).
