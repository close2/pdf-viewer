# 5080 — The broker and the worker speak in frames, and each side reads the other's as untrusted

Session 2609. Status: **accepted and built** (`print_windows::confined::wire`). ADR 5077.

## Decision

1. **A frame is a JSON header and a byte payload**, each length-prefixed (`u32`, `u64`,
   little-endian). Names, numbers and report lines go in the header through the workspace's own
   JSON writer; the one large thing a message has — the document, a package, a band stream, a PNG
   sample — goes in the payload, never escaped into JSON.
2. **Every length is held to a limit before anything is allocated**: headers to 16 MiB; the
   document to 2 GiB (`DOCUMENT_LIMIT`, refused by the broker before the worker starts); a package
   to the job object's ceiling; a call's payload to 1 MiB. A payload is read into a buffer that
   grows with what arrives, not one sized by the claim.
3. **A value of the wrong shape is a `WireError`, never a default.** The broker reads a worker that
   has read a hostile document; a malformed frame ends that worker.
4. **An error crosses by kind where the job words it by kind** (`NotWindows`, `PrinterNotFound`,
   `NoDefaultPrinter`) **and as its sentence otherwise** (`Error::Brokered`), so a report reads the
   same in either process.
5. **The order**: hello (the worker's win32k state), start (path, name, command line, password,
   confinement line; payload the document), then calls and answers, then done (lines, status,
   report; payload the package where the caller takes it).

## Consequences

Unit tests read every value back as written, refuse a payload past its limit and a frame cut
short; `tests/confined_worker.rs` runs the whole protocol on Linux.
