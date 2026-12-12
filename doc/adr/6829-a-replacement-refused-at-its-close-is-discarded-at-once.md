# 6829 — A replacement refused at its close is discarded at once

Session 2828. Status: **accepted and built** (`crates/pdf-projfs`, `crates/windows-projection`).
Amends ADR 6781's second cost. RFC 0003 section 5.2; A1404, A1532; ADRs 6749, 6781; `doc/todo/35`.
Tested by `crates/pdf-projfs/tests/writes.rs` (every platform) and `tests/projected.rs` (Windows).

## Context

ADR 6781 stages a copy onto `pages/NNNN.pdf` or `meta/info.json` when Windows asks the first
write into the placeholder, and writes it when the handle closes. The core can still refuse at
the close: bytes that are not a document are the ordinary case. Windows has by then made the file
full, and ADR 6781 left it as the person's, removed by `clear`. Until the projection stopped,
every program that opened the name read the refused bytes in place of the page the document still
held there. The tree said one thing and the document another.

## Decision

1. **`Provider::written` says what becomes of the file.** It answers `Result<(), Unwritten>`,
   where `Unwritten::Kept` leaves the file in the folder and `Unwritten::Discarded` has the
   projection remove it from inside the close notification. That is `PrjDeleteFile` with
   `PRJ_UPDATE_ALLOW_DIRTY_DATA`, the call `forget_all` already makes for a committed copy.
2. **A refused replacement is `Discarded`.** The name held the document's page before the write,
   so the next read is the provider's again and serves that page. The core's sentence is logged,
   and it says the file was removed. The bytes are still wherever the person copied them from.
3. **A refused copy under a new name stays `Kept`**, as ADR 6749 decided. Nothing of the
   document was under that name, so the file shadows nothing, and it is the only copy the person
   can see of what they wrote.

## Cost

- Removing the file is not reported to the program that wrote it. Windows reports the close
  after the fact, and the log is still the only place the refusal can be read.
- A discard that Windows itself refuses leaves the file as `Kept` would have left it. There is no
  log line for that case, because the provider has already logged the refusal of the bytes.
