# 4138 — A worker's count and a mount's writes are bounded where they arrive

Session 2425. Status: **accepted**. Context: review 2395 findings F16 and F18; RFC 0003 section 6;
`CLAUDE.md` principle 3.

**F16.** The broker took the worker's page count unbounded, and `pages/`, `renders/NNNdpi/`,
`images/` and `text/` built one name per page before the listing was compared with
`Config::max_entries`. RFC 0003 section 6's worker is hostile by design, and a count near 2^60
sized an allocation the broker could not make — a capacity-overflow panic in the test, an allocation past memory for a smaller lie. Two checks now: the count is refused where it is
read past `MAX_PAGES` (2^20), the ceiling `pdf_model` walks §7.7.3.2's tree under, so no
document this build reads can honestly have more — `WorkerError::Declined`, `EIO`; and a
directory of one name per page compares the page count with the ceiling before it builds the
first name.

**F18.** `Config::max_staged_bytes` bounded one write in flight, and a caller could open as many
as it liked. `Config::max_staged_total` (1 GiB by default) bounds them together; the mount keeps
the running sum, and a write or a growing truncation past it is refused by name,
`VfsError::InFlightFull`. Its number is `EFBIG`, as `TooLarge`'s is: a new errno would be a new
kind in `pdf-vfs-ffi`'s fixed C table for a refusal whose remedy is the same, and the sentence
tells the two apart. `flush` no longer copies the staged bytes into the worker's question: it
moves them in and back out, whatever the outcome, so a refused flush leaves the write in flight.

Left: the *number* of writes in flight is not bounded on its own; an empty one holds a path and a
few words, and the kernel's limit on open descriptors bounds how many a FUSE caller can make.
