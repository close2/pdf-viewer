# 4384 — A repeated or unread packet sends an XFA redaction whole

Session 2513. Status: **accepted**, built. Context: review 2489-Z11; ISO 32000-2 §12.5.6.23 and
§K.2; ADR 3789 (an uncertain splice is never written); A834 (removed, never covered).

## Context

The redaction reads each packet by the first entry of its name. In the array form a second
`datasets` entry was never read, so a value it held survived a redaction that reported `Spliced`;
the stream form took the first `datasets` child the same way. A stated `config` packet that did
not read was dropped and the defaults followed, so `config.unfollowed()` could not see mapping
rules it states.

## Decision

`redaction::other_packets` goes whole where a packet name repeats — among the array's names, or
among the root's children in the stream form — and where a stated `config` packet does not read,
each with a reason that names the packet. Nothing in §K.2 says which of two same-named packets is
the form's, and §12.5.6.23's "remove all traces" is not answered by guessing. Names are compared
through a set, so a long array costs its length.

## Consequences

Reading for display still takes the first packet and the defaults for an unread `config`, and
now says so: `Resource::read` records the new class `model/xfa-config-unreadable` (§K.2) at the
packet's stream, and `pdf-archive`'s mapping places it on section 5.1's base row as it does
`model/xfa-reference-undefined`, the packet crossing as written.
