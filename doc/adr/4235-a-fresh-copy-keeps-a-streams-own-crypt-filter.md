# 4235 — A fresh copy keeps a stream's own crypt filter

Session 2450. Status: **implemented**. Amends ADR 4219's consequences. Context: ADRs 3682 and 3685
(`carried_stream_dictionary`); ISO 32000-2 §7.4.10, Table 14, §7.6.6, Tables 20, 25 and 26.

## Context

`carried_stream_dictionary` takes a stream's §7.4.10 `/Crypt` stage off when the stream is carried
into another document, because the reader has applied it already and the destination's `/CF` is
not the source's: the stage would name a filter the destination does not define, or one of the
same name under another key. `Assembly` applied it to every stream it copied out of an encrypted
source, so `pdf_syntax::write::fresh_copy` (ADR 4219) dropped the stage as well. That copy states
the source's own encryption dictionary, though, `/CF` included, so the reason does not hold there.
A stream the producer put under a filter of its own came out under the default `/StmF`.

## Decision

- `Assembly::carry_crypt_filters_of(source)` records that the output's encryption dictionary is
  that source's own. A stream copied out of that source keeps its dictionary whole, `/Crypt` stage
  included. Only `fresh_copy` sets it.
- The writer already selects a stream's filter the way the reader does (`Protected::method`):
  the stage's `/Name` is looked up in the output's `/CF`. A named filter therefore encrypts the
  stream again under that filter's method, at the object number the copy writes it at.
  `Identity`, or a stage with no `/Name` (Table 14's default), leaves it in the clear.
- Table 14 says the name "shall correspond to an entry in the CF entry of the encryption
  dictionary". The copy's `/CF` is the source's, and the same file key drives every filter of
  the standard handler, so the name keeps its meaning. ADR 4219 already refuses a public-key
  filter that holds a key of its own.

## Consequences

The copy encrypts each stream the way its producer chose. Test:
`encryption_fixtures::a_fresh_copy_keeps_each_streams_own_crypt_filter`, a revision 4 file with
one stream under its own RC4 filter beside an `AESV2` default, and one under `Identity`. Every
other verb still takes the stage off, since each writes its own encryption dictionary or none.
