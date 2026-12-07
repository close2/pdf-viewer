# 4959 — A signature's field is named in the archive report by its link

Session 2594. Status: **accepted**, built in `pdf-transform` (`archive::signatures`). Context:
review 2496's B01 under the owner's A1744; ADRs 4657, 4741, 4761; record 2591's left item.

## Decision

- `archive::SignatureAt` names what holds a signature: a field by its `QualifiedName` (§12.7.4.2,
  a link to its parent's), a nameless field or widget by its object, a permissions entry by its
  words. `SourceSignature::at` and `signatures::remaining` carry it; the report's text and JSON
  write it out with `Display`, where they are written.
- One walk's `Names` builds each field's name once from its parent's and decodes a `/T` held in a
  string object once, by that object.
- A refusal because signatures remain names the first eight and counts the rest.

## Witness

`signatures::tests::a_chain_of_signed_fields_sharing_one_long_name_is_named_by_links`: record
2569's chain, 4096 signed fields nested and listed on their page, each `/T` the same 64 KiB string.
Each name as text was up to 32 copies of the string (the walk's `MAX_DEPTH`), so 4096 of them were
about 8 GiB; now every name shares the one decoded string, and the test's process peaks under
64 MiB.
