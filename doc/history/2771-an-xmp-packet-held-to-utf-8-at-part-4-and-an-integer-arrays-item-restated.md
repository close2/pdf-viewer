# 2771 — An XMP packet held to UTF-8 at part 4, and an Integer array's item restated

Lane 4, the PDF/A converter, in `pdf-viewer-lane4` on branch `round-2771` (`main` after 2767).
ADRs 6373 and 6374; 6375 to 6380 unused; Q2272 unused.

**The row and its answer, landing together (ADR 6373).** `metadata/xmp-packets-encoded-as-utf-8`
binds part 4 and its flavours: ISO 19005-4 section 6.7.2.1 holds every metadata stream to ISO
32000-2 §14.3.2, which Issue #296 corrects to ask for UTF-8 (ADR 3581); parts 2 and 3 embed the
packet in ISO 32000-1:2008, which states none. One question, whether the bytes are UTF-8, answers
every case, and the message names the encoding a mark states. `6-7-2-1-t01-fail-e` leaves
`tests/corpus.rs`'s table: it now agrees. The converter's answer is `Mechanical`
(`packet-restated-in-utf-8`): `producers_packet`'s restatement, written as a third framing edit
where no editor touches the packet. It declines a packet whose XML declaration names another
encoding, which XML 1.0 section 4.3.3 would read as false of the restated bytes. No profile names
the row: a lossless rewrite never stops a conversion. **A packet no mark leads**: `pdf_model::xmp`
reads it as UTF-8 only, XML's own rule; bytes that are not UTF-8 are `NotText`, under the
well-formed row at every target and this row at part 4. Both tests failed first; the converter's
twice (nothing reported; then refused, the census naming the row). veraPDF passes the conversion
of `6-7-2-1-t01-fail-e` at 4 (and at 4e).

**The `8.0` item (ADR 6374).** The XMP Specification spells an `Integer` as a signed decimal
integer, and an array of `Integer`'s item is a value of that type, so ADR 6077's argument applies:
`8.0` names the integer eight. `pdf_model::xmp::restate_array_items` restates an item's text on
`restate_simple_value`'s terms (one shared `restated_spans`); the converter offers it after the
simple value, under the existing `value-in-its-types-spelling`. The fixture failed first as
`Unauthorised`. `6-6-2-3-1-t14-fail-c` and `6-7-2-t14-fail-c` now convert to 2b unauthorised, and
veraPDF passes both at 2b.

**Moved.** Three conversions, each passing veraPDF at its flavour: `6-7-2-1-t01-fail-e` at 4, and
the two `t14-fail-c` sources at 2b. **Ledger:** §14.3.2 stays `implemented`; its note says what is
now and names both new tests. **The walk:** Stages 2, 3 and 5 and the whole walk rest on files
changed here; each was read whole against the diff (a Sonnet helper's pass, checked here), nothing
was false, and all four were stamped.

**Gates.** `final.sh` over `-p pdf-archive-convert -p pdf-archive -p pdf-model`, stamps equal: fmt 0,
clippy 0, bins 0, windows 0, nextest 0 (5158 of 5158, 52 skipped), doc 0, conformance 0, fuzz 0,
gates_bins 0, corpus 0 (part 4's 6.7.2.1: 5 agreed), archive_corpus 0; audit difference 0 and 0.

**Left, in order.** (1) Q2257's answer. (2) A packet whose XML declaration names UTF-16, which
the restatement declines: respelling the declaration is the remaining route.
