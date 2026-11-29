# 4018 — Position decides between an ordinary and a compressed copy

Session 2362. Status: **accepted**; supersedes ADR 0395's "a number found in both places belongs
to the ordinary object". Context: ADRs 0395, 2526; review 2326 finding F08; ISO 32000-2 §7.5.6,
§7.5.7.

## The decision

A rebuilt table, and a cut chain's numbers left to their headers, can hold one number both at the
outermost level and in an object stream. The copy further into the file now wins. The object
stream's header position stands for its members. §7.5.6:

> When a PDF reader reads the PDF file, it shall build its cross-reference information in such a
> way that the most recent copy of each object shall be the one accessed from the PDF file.

An update is appended, so where the layering is lost, position is the evidence of recency. The
scan already applies this to two headers. ADR 0395 read §7.5.7's sentence ("If either an object
stream or a compressed object is deleted and the object number is freed, that object number shall
be reused only for an ordinary (uncompressed) object other than an object stream") as deciding
every collision. That sentence governs a *freed* number. An update that replaces an ordinary object
may write the new copy into a new object stream, and the old rule read the original revision. The
freed-number reuse the sentence describes is written by a later update, so position reads it as the
ordinary object, as before.

`XrefTable::enter_compressed` replaces the scan's entry in a scanned table, because the caller has
weighed the two copies. In a cut chain, a number a section that was read describes is still that
section's. `CompressedRecovery::already_at_top_level` counts the members declined to an ordinary
copy after their stream.

## What it changes

ADR 0395's census counted 23 collisions in the crawl, and the 7.5.7 ledger note records that each
is named by a stream whose decode stops short. The census did not record the order. Where such a
stream stands after the ordinary copy, the number now reads as the stream's lost member: null,
logged as `OBJECT_STREAM_MEMBER_LOST` under ADR 0366, rather than the older ordinary copy taken
silently. A file whose object stream reads and stands after the ordinary copy now reads the
compressed copy. That is the reading §7.5.6 gives, and
it is not a regression to clear by matching another reader.

The test is `a_rebuilt_update_reads_the_copy_further_into_the_file` in
`crates/pdf-syntax/tests/reader_review_2326.rs`, in both orders.
