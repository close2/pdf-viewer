# 6326 — An XMP packet is UTF-8 at part 4, and its row lands with the converter's answer

Session 2765. Status: **accepted**. Context: ADR 1004, which records the erratum;
ADR 3581, which makes an agreed erratum the standard; ADR 6302, which restates such a packet in the
converter and named this ruling for the validator's lane. Clauses: ISO 32000-2 §14.3.2 as Issue #296
corrects it; ISO 16684-1 section 7.1; ISO 19005-4 section 6.7.2.1.

## The reading

`crates/pdf-archive/tests/corpus.rs` ruled veraPDF's `6-7-2-1-t01-fail-e` (a UTF-16 packet behind a
byte-order mark, expected to fail part 4) against the corpus, because no standard it had read states
an encoding. One does.

- ISO 16684-1 section 7.1 names UTF-8, UTF-16 and UTF-32, and leaves the choice to the standard that
  embeds the packet.
- Part 4 section 6.7.2.1 holds every metadata stream to what ISO 32000-2 §14.3.2 makes one. The
  validator already reads it so: `metadata_streams_state_their_type` is that construction.
- §14.3.2's paragraph below Table 347 gains, by the working group's Issue #296, the sentence that all
  XMP metadata in PDF shall be encoded as UTF-8. The held copy is
  `doc/errata/site/docs/32000-2-2020/clause14.md`, and `doc/md/`'s §14.3.2 predates it.
- Under ADR 3581 the corrected sentence is the standard, so **the corpus is right**.
- Parts 2 and 3 embed the packet in ISO 32000-1:2008, whose 14.3.2 states no encoding, and Issue
  #296 corrects ISO 32000-2 alone. The requirement binds part 4 and its two flavours only.

## Decision

The ruling is now `SpecAgainstUs`, with the sentence above, and the two sentences of
`table/metadata.rs` that said no standard states an encoding now say which one does.

**The row is not added in this round, and it must not land alone.** A requirement the validator binds
at any target and the converter has no answer for fails `pdf-archive-convert`'s
`the_unconsidered_requirements_are_the_ones_this_file_names` on arrival, by design: that census is
held to equality. The converter is another lane's this batch. So the row and its answer are one
change, made by a round that owns both crates:

1. The validator: a part-4 row (say `metadata/xmp-packets-encoded-as-utf-8`, ISO 19005-4 section
   6.7.2.1 by way of §14.3.2) reporting a metadata stream whose bytes start with a UTF-16 or UTF-32
   byte-order mark, or are not UTF-8. Test failing first on `6-7-2-1-t01-fail-e`, and the ruling
   removed.
2. The converter: a `Mechanical` answer whose rewrite is `prepare::metadata::producers_packet`'s
   restatement (ADR 6302), with the decision table, `config.rs`'s lists and the three profiles' site
   entries. veraPDF then judges its target-4 output, which ADR 6302 found failing.

Until then the tree says what the standard requires, and that this crate does not yet check it.
