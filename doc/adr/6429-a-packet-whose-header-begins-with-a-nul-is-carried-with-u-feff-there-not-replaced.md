# 6429 — A packet whose header's `begin` value is a NUL is carried with U+FEFF there, not replaced

Session 2778. Status: **implemented**. Builds the route ADR 6406 found. Context:
`crates/pdf-archive-convert/src/prepare/metadata.rs` (`producers_packet`, `begin_respelled`,
`prepare_fresh_packets`, `respell_begins`); ADR 6302 (the restatement every editor starts from),
ADR 6373 (the framing edit that writes a restatement), ADR 3913 (stray character data), ADR 6407
(a declaration not respelled), ADR 5013 (a row whose rewrite loses nothing decides itself); XML 1.0
sections 2.2, 2.6 and 4.3.3; ISO 16684-1 sections 7.1 and 7.2; ISO 32000-2 §14.3.2; ISO 19005-2
section 6.6.2.1 and ISO 19005-4 section 6.7.2.1.

## Context

pdfCabinetOfHorrors `balloon_a1b_jp2k.pdf`'s catalog packet opens with `<?xpacket begin=`, and the value between its quotation marks is a NUL. That is
its one byte outside printable ASCII. XML 1.0 section 2.2 admits no NUL as a character, so the
packet is not well-formed and fails `metadata/xmp-packets-well-formed` at 2b and 4. The row's one
answer was the fresh packet, at the loss `metadata-packet`. That loses the title, the history, the
extension schemas and every other property the producer recorded.

## The reading: nothing is lost

- The header is a processing instruction. XML 1.0 section 2.6 makes one no part of the document's
  character data and passes it to the application. ISO 16684-1 section 7.2 lets one stand wherever
  RDF/XML allows, and clause 6's data model holds properties, none of which is in it. Respelling
  the value changes no property, value or character.
- The value written is U+FEFF, which §14.3.2's EXAMPLE writes (as does Annex H.4's). In UTF-8 it is
  true of the bytes. No mark leads, so XML 1.0 section 4.3.3 makes the packet UTF-8, and a NUL names
  no encoding. The respelling states nothing the bytes do not.
- So it is `Mechanical`, `packet-header-begin-respelled`. It is not `Stated` as ADR 3913's cut is,
  because that text is character data an XML reader reads, and a NUL is no XML character at all. It
  is not ADR 6407's declined repair either: a NUL makes no claim that the respelling contradicts.

## Decision

- **`producers_packet` respells a header whose `begin` value is one NUL**, after the UTF-8
  restatement, so every editor starts from the respelled packet.
- **`prepare_fresh_packets` passes a packet over** where its respelled bytes break none of the
  three packet rules by their own judgement (`pdf_archive::packet_faults`). It does so only where
  that holds of every packet the rows failed at. Otherwise every failing packet is replaced as
  before, so the row keeps one answer. The test asks for no fault of the three, so at part 4 a
  respelled packet breaking the data model, which part 4 does not bind, is still replaced. No
  source shows that case.
- **A fourth framing edit** in `prepare_headers` writes the respelled packet where no editor touches
  it. It is read back against the three rules, and `count_framing` counts it wherever the stream is
  written.
- **The rows' answer.** `answer_of` routes the fresh packet's loss to the respelling where
  `Prepared::begins_respelled` holds. `decided_by_the_file` takes it ahead of any configured answer,
  because a `preserve` would replace a packet the respelling keeps whole (ADR 5013's rule).

## Consequences

- Once its packet parses, the source meets rows it could not be judged by before. The output's own
  check judges those, as for every rewrite. A respelled packet that fails one is refused there by
  name. `balloon_a1b_jp2k` fails none.
- `doc/pdf-a-mitigations.md` keeps its row for the fresh packet. The respelling is a narrower
  answer ahead of it, not a new remedy for an operator to choose.

## Tests and evidence

`packet_header_begin::a_packet_whose_header_begins_with_a_nul_is_carried_with_u_feff_there` runs a
part 1 claim at 2b and a part 4 claim at 4. It failed first, at 2b, with
`Unauthorised { rewrite: FreshMetadataPacket }`. It passes now: the producer's property crosses,
and the header opens with U+FEFF. `a_nul_begin_in_a_packet_the_respelling_leaves_malformed_changes_nothing_the_row_answers`
holds the fresh packet's answer where the respelling would leave the root unclosed.
`balloon_a1b_jp2k.pdf`, refused at 2b and 4 on `main`, is now written at both with nothing
authorised. This tree holds both outputs conforming. veraPDF finds them compliant at their own
flavours, with 144 rules passed at 2b and 109 at 4, and none failed. The written packet holds every
element the producer's did.
