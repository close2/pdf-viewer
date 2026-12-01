# 4156 — A `put` streams into the mount, and a full mount is `ENOSPC`

Session 2430. Status: **accepted**. Context: review 2395 finding F09; ADR 4138; RFC 0003 section 5.4.

The KIO face collected an upload into one `QByteArray` with no ceiling and only then called
`quorra_vfs_write`, where `Config::max_staged_bytes` is checked. A large copy was held whole in the
worker before the refusal, and one larger than memory killed the worker instead of being refused.

The C ABI now carries the core's staged transaction: `quorra_vfs_create`, `quorra_vfs_write_at`,
`quorra_vfs_flush`, `quorra_vfs_release`, addressed by the core's `StagedId` as a `uint64_t`. The
face writes each block as it is read, so the core refuses the block that passes the ceiling and
the face never holds more than one block; the commit point is still the end of the `put`, as RFC
0003 section 5.4 says. The KIO harness offers 600 MiB a mebibyte at a time and is refused, by
name, after 513. `quorra_vfs_write` stays, for a caller that already holds every byte.

ADR 4138's second ceiling (`max_staged_total`, every write in flight together) gets its own
number, `ENOSPC`, rather than sharing `EFBIG`: the remedies differ — a write past its own ceiling
is too big whatever else happens, while room in the shared ceiling comes back when another write
finishes. The kind count moves from 13 to 14, so `quorra_vfs_abi_check` refuses a caller built
against the old header, and `pdf-fuse` hands the kernel `ENOSPC`. The KIO face keeps the sentence
(`ERR_WORKER_DEFINED`) rather than `ERR_DISK_FULL`, whose words would say a disk is full.
