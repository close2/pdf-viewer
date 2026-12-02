# 2470 — The viewer core, the host layer and the C ABI audited since the last audits

This is a read-only audit of main at `e6899f6d3`. It built nothing and ran no gate. I worked in the
worktree `pdf-viewer-audit`.

The question is what changed in `viewer-core`, `viewer-host` and `viewer-ffi` since `a9e3fe024`:
about 7,700 added lines over 26 commits, outside fixtures and tests. The main subjects are the fresh
copy a refused update offers (ADRs 4172, 4219, 4220), the one writer for every window's file
(ADR 4031), the revocation fetch and the store save (ADRs 4197, 4201, 4215, 4216), the next page
read ahead and the page just left kept (ADRs 4227, 4228, 4243 to 4245), the memo budget and the
annotation author as host settings (ADRs 4171, 4175, 4191), the extraction and read-only press
asked at the reader's level (ADRs 4177, 2316-R07), dropping a file on a window, the menus and keys,
and the new `quorra.h` entries.

The code was read three ways: as a reader whose work must reach the disk, as a host author holding
only `quorra.h`, and as a student. The priorities were data loss on save, undefined behaviour at
the ABI, a restriction that cannot become an ask, and work added to the launch path. Each finding
names the failing test a fix round writes first.

To avoid filing anything twice, I checked the findings of reviews 2307 to 2398, 2466 and 2468 that
name these crates. Two candidates were already filed and are left out: 2468-S03 (every fetched 2xx
body is written into `/DSS`) and 2466-B01 (the confined read-ahead thread asks the host for a face).
2342-H05's overwrite and 2378's attachment overwrite are fixed in this range by `write_new`.

The findings are in `doc/reviews/2470-viewer-core-host-and-abi-since-the-last-audits-audit/findings.json`,
ids `2470-V01` to `2470-V15`: **15 findings: 5 medium and 10 low.** None is high.

## The findings

| id | severity | one line |
|---|---|---|
| V01 | medium | The core clears the unsaved mark when it hands the bytes to the host. If the host's write then fails, the mark is already gone, and no command can put it back. |
| V02 | medium | `write_new` reports a save once `write_all` and `flush` return, with no `sync_all`. A disk-full or quota error reported at writeback or close is lost, and the window says "saved". |
| V03 | medium | The confined save checks the worker's update against the path as it is on disk now, not against the file the worker was given. After an atomic replace, every save is refused with no other route. |
| V04 | medium | `Open::asking` holds one question, and every ask overwrites it. A held save can be dropped by a later press or extraction, and its postSave never fires. The reader's "yes" then releases the wrong operation. |
| V05 | medium | "Save a copy" (`SaveFreshCopy`, `quorra_window_fresh_copy`) acts on whichever document is focused when the reader answers, not the one the offer named. |
| V06 | low | `SaveRevocation` marks the store before the save's level is asked. A declined or refused store save still makes the next plain save write `/DSS`. |
| V07 | low | `QUORRA_ACT_SAVE_REVOCATION` reaches a `quorra_viewer` caller with no function to carry it out. The header also says fetched material is "never written into" the document, which the window's act contradicts. |
| V08 | low | Four header statements are wrong: `quorra_event_bytes` does not list FRESH_COPY; `quorra_events_bytes` does not exist; `quorra_window_idle` says any call cancels the read; and a Rust doc says "nine" of ten words. |
| V09 | low | `quorra_revocation_material` takes its URL lossily, while the other two text parameters added in this range answer NOT_UTF8. |
| V10 | low | The annotation author keeps inner line feeds, which makes `QUORRA_OWED_PREFERENCES`'s record ambiguous and puts control characters into `/T`. |
| V11 | low | The kept pages and the memo are each held to the budget separately, not together, so a host's B bytes can be 2B. The header's sentence names only images and profiles. |
| V12 | low | A held extraction whose file is no longer listed, or a held press on a document no longer focused, answers "yes" with silence. |
| V13 | low | A panicked read-ahead is written only to the trace, although the doc says the window says it. Under release's `panic = "abort"` the branch cannot occur, and the speculative read aborts the window. |
| V14 | low | The §12.3.3 doc line of `activate` now heads `read_only_press`, and `activate` is undocumented. |
| V15 | low | A dropped `file:` URI whose name's octets are not UTF-8 is refused, although the chooser opens the same file. |

## What held

- **Restrictions are asked in one place.** The person's extraction asks `Operation::Extract` at the
  reader's level. A press on a read-only annotation asks `ChangeReadOnly`. The fresh copy passes the
  save's own level. The revocation fetch asks the submissions level, and the host declines it by name
  while another question is waiting. No new refusal is hard-coded at the point of an operation. V04
  and V05 are about which held question a later answer reaches, not about whether a restriction is
  asked.
- **No window writes over anything.** Every window writes through `saving::write_new`
  (`create_new`, the next free name, never the document, a half-written file removed). The confined
  path checks the update's prefix. The fresh copy is written only if it begins `%PDF-`.
- **The read ahead is bounded and invalidated.** It starts only after every page on the screen is
  presented and with a non-zero budget. Any command cancels it. It is dropped when the ink, the
  document or the page's presence moved. `Open::stale` empties what is kept, `MemoBudget` refits it,
  and nothing is added to the work before page one. The launch path gains only a channel and a
  copy of the words.
- **The ABI's new functions** check every pointer for null and accept a null `bytes` only with a
  zero `len`. They take no struct by value, so `QUORRA_ABI_VERSION` stands. Every new
  `QUORRA_EVENT_*`, `QUORRA_OWED_*`, `QUORRA_ACT_*` and `QUORRA_READER_*` value matches its Rust
  enum. Release builds abort on a panic, so none unwinds across the boundary.

## Read and not read

I read in full: `viewer-host/src/saving.rs`'s writers, the save, store and answer paths of
`viewer-core/src/viewer/editing.rs`, `viewer/read_ahead.rs`, `open/kept.rs`, `viewer/navigation.rs`'s
revocation material, `viewer/pointer.rs`'s press question, `revocation_fetch.rs`, `preferences.rs`,
`dropping.rs`, `attaching.rs`'s reader, the read-ahead and save methods of `native_window.rs`,
`loading.rs`'s `ReadingAhead`, the `quorra.h` diff, and the new functions in `abi/host.rs`,
`abi/queries.rs`, `abi/edits.rs` and `abi/window_calls.rs`.

I skimmed: `said.rs`, `policy/launched.rs`, `policy/media.rs`, `script_asks.rs`,
`printing/sheet_drawing.rs`, `viewer/media.rs`'s form clocks, the launch-path diff, and the C
examples.

I did not read: `menu.rs` and `keys.rs` beyond their outlines, `notes.rs`'s signature sentences
(audited by 2468), `video.rs`, `sound.rs`, `interact/rich_media.rs`, and the toolkit hosts outside
these three crates.

## Fix groups, in order

1. **save-outcome** (V01, V02, V03, V06): the mark comes off only once the file is on disk and
   synced, a host can report a failed write, the confined check runs against the handed-over file,
   and the store flag is set by the written save.
2. **one-question-at-a-time** (V04, V05, V12): the core refuses a second question by name while one
   is out, the fresh copy is addressed by document, and a "yes" that releases nothing says so.
3. **header** (V07 to V11): `quorra_save_revocation` or a stated absence, the four wrong statements,
   strict UTF-8 for the URL, a clean author, and the budget's sentence.
4. **teaching** (V13 to V15): the read-ahead panic said or the abort written down, the doc comment
   moved, and drops of names that are not UTF-8.
