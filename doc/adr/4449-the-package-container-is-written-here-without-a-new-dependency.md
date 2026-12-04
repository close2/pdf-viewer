# 4449 — The package's ZIP container is written and read here, without a new dependency

Session 2523. Status: **accepted**. RFC 0017 §4.1 ("deflated through the workspace's `flate2`");
`doc/stack.md`.

## Context

An XPS package is an OPC package in a ZIP archive (ECMA-388 section 9; ECMA-376 Part 2 Annex C). The
writer needs local headers, a central directory and CRC-32s; the reader needs the same, under a
budget, because `xps::read` takes bytes from wherever they were handed over and is fuzzed. A ZIP
crate would bring ZIP64, encryption, data descriptors and other methods that the package never uses
and the reader would then have to refuse anyway.

## Decision

1. **`print_job::xps::zip` writes methods 0 and 8 and reads only those**, with no ZIP64: a part or
   archive past 4 GiB, or more than 65 535 parts, is refused with `ZipError::TooLarge`. Deflate and
   CRC-32 are `flate2`'s (`DeflateEncoder`, `DeflateDecoder`, `Crc`), PNG is `png`'s — both already
   in the workspace, so `doc/stack.md` gains no row.
2. **Every inflated byte is counted** against `Limits::package_bytes`, each part's stated size is
   checked before and after inflating, and its CRC-32 after. The `xps_read` fuzz target runs the
   reader under small limits.

## Consequences

A job past 4 GiB cannot be written; RFC 0017 §3.8's `--max-spool` refuses one at 512 MB first. The
module is about 300 lines that a reader of the crate can check against the APPNOTE in one sitting.
