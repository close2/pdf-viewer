# 4303 — The decoder worker makes threads and no process

Session 2465. Status: **accepted**. Context: the owner's `doc/questions/A1609` (construction 1 of
`doc/questions/Q1609`); ADR 4060 (the interpreter's thread rule); ADR 4283 (`DCTDecode` in
`pdf-sandbox`); ADRs 1433 and 1513 (the bands); ADR 3133 (the worker's two bounds). ISO 32000-2
§7.4.8 is the filter; its ledger row does not move.

## Context

`pdf-sandbox-worker` decoded a `DCTDecode` frame whole, on one core, because its filter admitted no
thread. In place the same frame is cut into bands at its restart intervals, or at the rows an entropy
pass finds, and the bands run on `rayon`'s pool. That difference was most of the 450.8 ms
`issue12841_reduced.pdf` turned in through the worker (ADR 4283).

## Decision

1. **`Profile::Decoder` takes the interpreter's thread rule.** `clone` passes only with
   `CLONE_THREAD` in its flags (a `Qword` `MaskedEq`), and `clone3` is answered `ENOSYS` by a second
   filter installed first, so `glibc` falls back to `clone`. Both are ADR 4060's, now applied to
   both profiles that make threads.
2. **Three calls join the decoder's list**: `rseq` and `set_robust_list`, which `glibc` makes inside
   a new thread, and `sched_getaffinity`. The third was not in the answer's list. `strace -f` over
   the probe found it: the standard library asks `pthread_getattr_np` for the stack of every thread
   it starts, and `glibc` answers that with the thread's processor set. Without it a thread dies by
   `SIGSYS` before its closure runs. It reads which processors the thread may run on and changes
   nothing.
3. **The pool is the size the parent says.** The parent passes `--threads <count>`, its own
   `rayon::current_num_threads()`, so the worker decodes on as many threads as the same frame would
   in place, four under the heavy-walk lock. The worker builds its global pool after the
   confinement, so every thread is inside the Landlock domain as well as the filter, and the pool
   names no thread: `prctl` stays off the list.
4. **One allocator arena.** The parent starts the worker with `MALLOC_ARENA_MAX=1`. `glibc` reserves
   64 MiB of address space for each further arena, and a pool's worth would spend the worker's
   gigabyte before it allocated a raster.
5. **The wait divides by the pool.** A worker on one thread cannot spend more processor time than
   the wall time that passes, so the parent waited for as long as the budget had left. A worker on
   `n` threads can spend `n` times as much, so `Allowance::start_on` divides what is left among them.
6. **The worker decodes in bands**, as in place: at restart intervals, and at rows too where the
   frame is decoded alone.

## Consequences

- `a_confined_decoder_starts_threads_and_no_process` (`pdf-sandbox` `confinement.rs`) holds the
  thread and three kills: `clone` with `SIGCHLD` alone (`fork`), with `CLONE_FILES`, and with
  `CLONE_PARENT`. It failed first with the thread killed by `SIGSYS` (status 31).
  `a_confined_decoder_names_no_thread` holds that a named thread is the filter's kill.
- `a_confined_decoder_cannot_ask_about_a_descriptor_at_all` still holds: `fcntl` stays off the
  decoder's list. The descriptor the worker is now handed (ADR 4304) is given back without it.
- The decoder's filter is wider by one thread rule. A thread shares the worker's memory, filter and
  exit; nothing on the list starts a program.
