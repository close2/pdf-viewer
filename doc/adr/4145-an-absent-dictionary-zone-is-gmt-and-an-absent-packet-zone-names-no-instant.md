# 4145 — An absent dictionary zone is GMT, and an absent packet zone names no instant

Session 2427, an archive round. Status: **implemented** (`pdf-transform`: `archive/prepare/metadata.rs`'s
`names_the_same_instant`). **Supersedes ADR 2748 section 2's rule** "a zone stated on one side only is not
equivalence". Context: review 2390 Q06; ADRs 2748, 3581, 3720. Clauses: ISO 32000-2 §7.9.4 (Errata
Collection 3 Issue #251), §14.3.4; ISO 16684-1 (Date); ISO 19005-4 section 6.1.3.

## Context

ADR 2748 held that a zone stated on one side only is not equivalence, reading an absent §7.9.4 zone as a
producer saying nothing. Issue #251, approved, makes it "the same as Greenwich Mean Time's timezone offset
(+0'00)", and an agreed erratum is the standard (ADR 3581); `spelled_date` already writes it so
(ADR 3720). `/ModDate (D:20250102030405)` beside `xmp:ModifyDate 2025-01-02T03:04:05Z` was refused as
two instants, and a `discard` profile restated it and wrote a history entry; the restated output's own
pair failed the predicate again, so every further pass restated it again.

## Decision

Each side reads an absent zone by its own standard. The dictionary's date names the GMT instant
(`Date::instant` already reads it so). The packet's date stating no zone names no instant: ISO 16684-1
leaves the zone unknown and has a processor assume nothing about it (quoted by the pdf-issues thread of
Issue #251 itself, `doc/errata/comments.jsonl`). So two zone-less dates are no longer equivalent — the
reading ADR 3720 gave the same pair — and a `discard` profile restates the packet with `Z`, after which
the output's pair names one instant and a second pass keeps it.

## Consequences

`kept_modification_date.rs` moves the zone-less/`Z` pair to the equivalent set and adds the zone-less pair
to the refused set and a second-pass test. A source whose two dates are both zone-less is now restated
under `as-shown`, `as-if-printed` and `only-metadata-loss`, and refused under the others.
