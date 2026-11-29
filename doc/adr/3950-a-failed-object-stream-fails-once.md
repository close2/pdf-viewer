# 3950 — A failed object stream fails once

Session 2330. Status: **accepted**. Context: ADRs 0260, 0366, 3257; review 2307 finding S06;
ISO 32000-2 §7.5.7, Table 16.

## The decision

`Document::expand_object_stream` remembers a failure as well as a success. The record of
expanded streams holds an `Expansion`, which is `Result<objects, ExpansionFailure>`. The failure
is one of four named cases: the object at the table's offset is not a stream (`NotAStream`), its
chain refused (`Undecodable`), Table 16's required `/First` is absent (`NoFirst`), or the header
is refused whole because `/N` is past the entry budget (`HeaderRefused`). The second lookup of
any member is a map read. `object_stream_members` reads the same record. Authentication clears
the record together with the objects (`encryption.rs`), so a stream that failed on ciphertext is
read again once there is a key.

## The bound and where its number comes from

The bound is one decode per object stream number. Before this change the number was the entries
naming the stream, up to `MAX_XREF_ENTRIES` = 2^23. The decoded-data cache does not hold a
stream past its own budget (`DECODED_BUDGET`, 4 MiB, ADR 0260), so a stream of up to
`max_stream_len` that inflated and then failed its header was inflated again for every entry
that named it. The repairs a failure logs are logged on the first reading. The log keeps one
entry per class and site, so that reading is the only one that could ever add one.

## The cost

A map entry per failed stream, which is no more than the successes already cost.

The test is `crates/pdf-syntax/tests/object_stream_budget.rs`, which counts filter runs through
`Document::decoded_streams().misses`.
