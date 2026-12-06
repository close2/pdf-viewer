# 4786 — The reader refuses a local header that is not its directory record's

Session 2572. Status: **accepted**. ADRs 4428, 4785.

## Decision

`xps::read` takes each part's bytes after its local header only where that header's flags, method,
time, date, CRC-32, sizes and name are its central directory record's, byte for byte (PKWARE's
APPNOTE section 4.4 states each field in both), and refuses the package otherwise. It read the
directory alone, so a damaged local file name was not seen: ADR 4785's new order put the middle byte
of `read_back.rs`' `a_damaged_package_is_refused` package in one, and the test failed. Check 3's
read-back is the half of the print check that speaks for the package a consumer receives, and a
consumer that streams the package reads the local headers, not the directory. Nothing the writer
writes changes.
