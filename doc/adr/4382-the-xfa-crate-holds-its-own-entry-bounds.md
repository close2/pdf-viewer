# 4382 — The XFA crate holds its own entry bounds

Session 2513. Status: **accepted**, built. Context: review 2489-Z08 and Z09; XML 1.0 sections 1.2,
2.2, 3.1 and 4.1; A1607 (a crate another viewer, and a C ABI, may call); principle 3.

## Context

`FormDom::from_xdp` is documented as the entry for bytes nobody has checked and `xml::parse` is
public, but neither compared its input with `MAX_PACKET_BYTES`: the bound was a sentence telling
the host to hold it. One start tag's attributes were bounded only by the bytes, duplicates were
kept with the first answering, and `&#0;`, `&#+65;` and `&#xFFFE;` were expanded.

## Decision

1. `xml::parse` refuses more than `MAX_PACKET_BYTES` as `XmlError::TooLarge { bytes }` before
   reading; `from_xdp` refuses the same as `PacketError::TooLarge { packet: "XDP", .. }`.
2. A start tag may state at most `MAX_ATTRIBUTES` (128) attributes, `XmlError::TooManyAttributes`
   past it: the template grammar's `field` names 22, so this is several times past a producer's.
   It also bounds the duplicate check below, a comparison with the tag's earlier names.
3. An attribute name, prefix and local part, stated twice in one start tag is refused as
   `XmlError::RepeatedAttribute(name)`: XML 1.0 section 3.1's *Unique Att Spec* is a
   well-formedness constraint and section 1.2 makes its violation a fatal error, so neither the
   first nor the last value is the reading. The tokenizer still leaves them to `parse`.
4. A numeric reference is read only where it is section 4.1's `CharRef` (digits alone, a
   lower-case `x`) naming a section 2.2 `Char`; any other is kept as written and answered for
   through `kept_reference`, the path an undefined entity already takes.
5. A `fuzz/` target, `xfa_layout`, drives `from_xdp`, `Template::read` and `lay_out` under a
   fixed-pitch host and asserts the node budget and parent order; `fuzz/seeds.sh` seeds it from
   the layout tests' fixtures.

## Consequences

A packet with a repeated attribute no longer reads at all, where it read before; the reading is
the standard's, and the error names the attribute. `pdf-model`'s whole-resource read wraps the
array's packets in an `xdp:xdp` element and checks the bound before the closing tag, so a
resource within ten bytes of the bound is now refused by `parse` instead, still by name.
