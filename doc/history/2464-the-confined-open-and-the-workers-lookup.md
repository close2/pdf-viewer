# 2464 — The confined open: the worker's lookup, the open's split, and review 2466's three

2026-12-02, worktree `pdf-viewer-lane5`. ADRs 4299, 4300, 4301.

- **Review 2466, failing first, then fixed.** B01 (high): two pages, the second naming an
  unembedded `/Verdana`; read ahead, rest, turn — the worker died out of step ("a frame whose kind
  or length this build does not define"). Now `confined_transport::link::while_the_host_waits`
  marks each frame's work, and any thread's request waits at one gate until the host waits on an
  answer (ADR 4300). Unit twin `exchange_gate.rs`. B04: 128 entries under one fingerprint; now at
  most eight, oldest gives way (ADR 4299). B03: `quorra-confined`'s event arms print only through
  `say!`, escaped and bounded; a source check holds `events.rs` to one `eprintln!` (ADR 4299).
- **The lookup** is not the open's difference: the same binaries, named against found, six runs,
  load 24 to 16 — BPC 3.358 → 3.340, bug1815476 3.194 → 3.337, opt_demo 1.683 → 1.570, EC3
  19.94 → 22.68 (in-process EC3 moved 22.03 → 18.30 in the same sitting); `worker_wait_ms` 0.002
  to 0.005 both ways. Nothing to cut.
- **The split** (`open_settle_ms`, `open_file_ms`, `open_command_ms`, `round_trip_ms`, six runs,
  load 7 to 8): the settling's two exchanges are the largest part on four of five documents,
  +0.28 to +0.42 ms; one round trip is 0.14 to 0.40 ms.
- **The cut.** `Confined::handle_all` sends a run of commands before reading the first answer;
  `quorra-confined` and the instrument send the empty viewport, policies and `Open` as one run.
- **The A/B** (both arms named, six runs, load 21 to 11), confined `cold_open_ms`: BPC 2.846 →
  2.720, bug1815476 2.726 → 2.518, opt_demo 1.707 → 1.472, WTPDF 5.522 → 5.261, EC3 18.08 →
  17.45. In band: WTPDF, EC3. Out: BPC, bug1815476 (their in-process arms in), opt_demo (its
  in-process arm out too). The switch is not argued; ADR 4301 section 5 names what is left.

Ledger: no row moves; nothing a page draws changes.

**Gates.** Over `-p confined-transport -p viewer-confined -p viewer-ui -p pdf-transform -p pdf-vfs`:
fmt 0; clippy `-D warnings --all-targets` 0; workers' `--bins` 0; nextest `--lib --bins --tests`
2046 of 2046, 34 skipped (0 expected); rustdoc 0; two public items added and none changed, so no
fuzz check; `cargo test -p conformance` 0. The counted launch 0 (37 banded, 0 outside).
