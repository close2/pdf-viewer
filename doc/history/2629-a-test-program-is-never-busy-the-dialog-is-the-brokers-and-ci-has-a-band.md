# 2629 — A test's program is never busy, the print dialog is the broker's, and CI's start has a band

2026-12-08, `pdf-viewer-lane4`, branch `round-2629` on `round-2627`. Record 2627's Left.

- **The race** (ADR 5237, trap 335): `quorra-sound`'s `pipe.rs` failed on CI with "Text file busy".
  Another test thread's `fork` during the stand-in's write copies the writing descriptor into a
  child until its `exec`. `--test-threads 64` failed 20 of 2 000 runs before and 0 of 7 000 after.
  `runnable::write_runnable` has `cp`, a child process, create the program. Eleven sites took it in
  `quorra-sound`, `pdf-sandbox`, `pdf-vfs`, `viewer-host`, `viewer-gtk` and `conformance`, among
  them `batch.rs`, whose in-process copy of `bounded.sh` is then run. `viewer-confined/tests/confined.rs`
  has one more, left because lane 5 is editing that file.
- **CI** (run 48170096597, `ci/round-2627-1`): the first run to reach the start's loop. It failed
  one probe: `administrators` read its file under the restricted token. On the notebook, with `TEMP`
  inheriting nothing, the same failure: the file's list keeps its creator's default entries,
  the logon SID's among them, and every token of the session carries that SID. The probe now writes
  the whole list from SDDL and reads it back (ADR 5239), and it holds in both. CI's band row is
  taken from that run's second and third starts by ADR 5223's rule.
- **The dialog brokered** (ADR 5238): the worker puts a `choose` call, and the broker opens
  `PrintDlgExW`, bounds the request to the document's pages and returns the choice. `--choose` is
  confined by default. Tested over real pipes on Linux and Windows. On the notebook, which has nobody
  signed in, the confined job reached the broker's dialog, and its refusal ("needs an interactive
  desktop") came back through the worker: the same report as `--unconfined`.
- A Windows run of `print-windows`' lib tests found `the_trays_offered_..._off_windows` asserting
  "no queue", which holds only off Windows. Its second half is now held off Windows.

**Gates.** Over `quorra-sound pdf-sandbox pdf-vfs viewer-host viewer-gtk print-windows
conformance`: fmt 0, clippy `-D warnings --all-targets` 0, gnu and msvc clippy of `print-windows
print-job pdf-sandbox` 0, the gnu lint 0, worker bins 0, nextest 1066 of 1066, rustdoc 0,
conformance 0. On the notebook: `print-windows`' lib 41 of 41, the binary's 9 of 9.

## Trap

335: a program a test writes, or copies into place, is written by a child process.

## Left

The `viewer-confined` site; `confined_worker.rs` on Windows (it prints to the default queue);
a person at the notebook to answer the brokered dialog; the C ABI's worker.
