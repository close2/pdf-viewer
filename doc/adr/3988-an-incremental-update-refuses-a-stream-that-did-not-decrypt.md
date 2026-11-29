# 3988 — An incremental update refuses a stream that did not decrypt

Session 2354. Status: accepted. Context: review 2334, finding P03; ISO 32000-2 §7.6.6, §7.5.6;
`pdf-transform`'s `update` verb; `Assembly::written` in `serialize.rs`.

## Decision

§7.6.6: "PDF readers and security handlers shall treat any attempt to access a stream for which
authorization has failed as an error." A stream whose decryption failed is held with empty data and
`decryption_failed` set. `write::incremental_update` re-encrypted it from its empty data, cleared
the flag and wrote it, so the producer's object was overwritten with nothing and no error was
raised — while `pdf-transform`'s `update` verb, refusing the same stream from a carried-in document,
said the writer refused it too. It now does: a replacement that is such a stream answers
`UpdateError::UndecryptedStream { object }`, before any encryption, in an encrypted document or an
unencrypted one (ADR 3283's `/Crypt` name with no handler). The whole-file writer already refused
it; the three writers now agree. Writing the replacement's empty data was the only alternative, and
it is the silent loss principle 1 forbids.

The refusal is checked before the cipher, so a stream the reader holds no key for
(`auth-event-ef-open.pdf`'s attachment, `incremental_update.rs`) is refused as
`UndecryptedStream` rather than as `UpdateError::Encryption`: the error §7.6.6 names is the
stream's, and naming the object tells the caller which replacement to drop.
