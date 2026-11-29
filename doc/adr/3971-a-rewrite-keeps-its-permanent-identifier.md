# 3971 — A verb that rewrites one document keeps §14.4's permanent identifier

Session 2350. Status: **accepted**. Context: review 2335 finding J08; review 2334 finding P01;
ADR 0955; ISO 32000-2 §14.4 with Errata Collection 3's Issues #328 and #691, Table 15.

## The decision

- **The serializer and the linearizer write the caller's case.** `Assembly` gains
  `set_permanent_identifier`, and `None` is the default. With `None` the file is "first written",
  and both elements of `/ID` are the digest of the bytes. With `Some` the file is the same
  document updated, so the first element is the one named and the second is the digest.
  `pdf_syntax::serialize::permanent_identifier` reads a source's `/ID[0]`.
- **The verbs are classified.** `optimize` (linearised or not), `pages` and an archival
  conversion (`archive`'s rewrite and its recovered path) rewrite one document and keep its
  first identifier. `split` and `merge` make new documents and write `[d d]`. Two pieces that
  shared a permanent identifier would say they were versions of each other. `merge::write` takes
  `Writes::NewDocument` or `Writes::SameDocument`, so the one engine under `merge` and `pages`
  writes each case.
- **The archive's `file-identifier` row is now true as written.** `archive/decision.rs` said
  the serializer wrote the source's permanent identifier, and it did not.

## Encryption

The serializer and the linearizer encrypt with revision 6. Algorithm 2.A takes nothing from
`/ID`, so keeping `/ID[0]` changes no key. Review 2334's P01 is about `write.rs`'s incremental
update to an R2–R4 document. There the key depends on `/ID[0]`, and that writer already keeps
it; this decision is the whole-file writers taking the same reading.

## Cost

Idempotence still holds. A second `optimize` keeps the first element it was given, and the
digest of the same bytes is the same.
