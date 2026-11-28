# 2342 — The platform hosts and the C ABI, audited

A read-only round over main at `c548d828a`, worked in the worktree `pdf-viewer-audit5`. It read the
C ABI (`viewer-ffi`, `pdf-vfs-ffi` and their two headers), the Qt, GTK and WinUI 3 hosts, the KIO
worker's use of the VFS ABI, and `viewer-host`'s shared reaction and policy code, against CLAUDE.md
principles 1 to 4, A501, A1128 and ADR 2125. The findings are in
[`2342-hosts-and-abi-audit/findings.json`](2342-hosts-and-abi-audit/findings.json), in review
2038's schema: **9 findings, none high, 2 medium and 7 low**. Nothing was built and nothing was
fixed.

Reviews 2307 to 2340 were checked for overlap. Not filed again: 2307-S01 (the toolkit windows and
the C ABI parse unconfined, which A1128 answered on 2026-11-28 and whose measurement it owes),
2313-S10 to S12 (NUL in copied text, whole-capacity slices, consumed handles on an early return),
2316-R04, R05, R08 to R10 and R12 (restriction controls and words), and 2325-Y02 (WinUI's UI
Automation). Two more sites of 2313-S12's shape were found and belong to that finding:
`quorra_render_ready_failed` returns `QUORRA_NOT_UTF8` without consuming the request it documents
as consumed (`abi/commands.rs:350-353`), and `quorra_prepared_hand_back` returns
`QUORRA_NULL_ARGUMENT` for a null viewer before taking `prepared` (`abi/rendering.rs:389-394`).

## Method

`abi.rs`'s pointer contract and `quorra.h`'s THREADS and MEMORY paragraphs were read, then every
`Box::from_raw` site, every `from_raw_parts` site with the guard above it, the preparation round
trip down to `Open::prepared`, the window's title composition and its owed records, and both
crates' `_free` entry points. `pdf-vfs-ffi/src/abi.rs` was read by range, and
`kio/src/pdfworker.cpp`'s consultation. Two Sonnet censuses ran: one parsed the Rust exports, the
headers and the C# imports and compared names, types, constants and struct fields; the other built
a host x operation table and traced what each host does with each event and owed record. Their
claims were re-read at the cited lines before any was filed.

## What holds

- **Memory at the ABI.** Every pointer is checked for null before use; every caller buffer is
  either built at the length written or guarded with a null-and-zero rule; every borrowed
  `const char *` the library returns is static. Owning handles are boxes released by their own
  `_free`, null-tolerant. A `quorra_prepared` handed to the wrong session or after a close is
  dropped by `Arc::ptr_eq` against the open document, not by its id (trap 104). A document id
  after `quorra_close` is a lookup that finds nothing, not a dangling handle.
- **No callbacks, so no re-entry.** `quorra_window` owes records in a batch the caller takes;
  nothing in either header is a function pointer. The handles the header says may move between
  threads (`quorra_render_request`, `quorra_preparation`, `quorra_prepared`, `quorra_vfs_file`) are
  moved across `std::thread::spawn` by the library's own Rust callers, which is where `Send` is
  checked.
- **The three descriptions agree today.** 395 functions and 40 VFS functions declared once on each
  side, 430 constants equal on all three, 11 structs equal in order and type, and every C# `bool`
  is marshalled as one byte. H07 is that two of the three comparisons are not tested.
- **The four levels in every host.** Qt, GTK and WinUI build their restriction menus from the
  same `viewer_host` rows (scope, operation, four levels, and the five machine acts) and apply the
  choice at runtime; WinUI through `quorra_window_restriction_read` and `_choose`. The menu is kept
  against `/HideMenubar` in all three. The KIO worker opens at `off` and asks at `ask` through
  KIO's modal channel.
- **One reaction table.** `NativeWindow::react` has an arm for every `viewer_core::Event` and no
  wildcard, so the three hosts react to the core identically; differences are only in what each
  does with a sentence, an owed record or an act.
- **Nothing eager in the toolkit launches.** `quorra-qt` and `quorra-gtk` read their arguments,
  start the opening on its own thread and bring the device up beside it; neither reads a
  configuration file, a recent list or the environment beyond the arguments. ADR 2125's bands
  are the measurement. WinUI's launch is not banded and is not measured on this machine.

## Findings, by fix group

- **G1 — saying out loud.** H01 (WinUI and `quorra_window` draw on the processor and the title
  does not say so), H02 (a hidden status line hides every refusal, warning and repair, and on
  Windows sends them nowhere).
- **G2 — Windows parity.** H03 (BEEP and STRIP dropped, while the library says the sound was
  played), H04 (find, open, notices and free text answered "not yet (N3a)" while the RFC calls N3a
  written).
- **G3 — host writes.** H05 (a save replaces an existing `.edited.pdf`).
- **G4 — ABI documentation and its checks.** H06 (statuses per entry point unstated), H07
  (signatures and layouts untested), H08 (the stated defaults omit ENFORCE's warn and two acts),
  H09 (three comments with wrong counts or orders).

## Not read

The C++ half of the Qt window beyond the chrome and the status bar; GTK's printing and rich-text
code; `viewer-host`'s sound, video and archiving modules; the confined host (`quorra-confined`),
which 2316 and 2338 covered; and the WinUI launch path's timing, which no gate measures.
