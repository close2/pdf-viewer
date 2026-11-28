# 3914 — An iccMAX profile this reader cannot draw through is written as its alternate

Status: implemented, in `pdf-transform` (`archive::icc`'s reading `ClaimedEdition`,
`Alternates::of` over every failed reading, and `archive::decision`'s row
`graphics/icc-profiles-claim-a-permitted-edition`). Session 2303, `doc/todo/72`'s zero-document
sites. Context: ISO 19005-2 section 6.2.4.2, ISO 32000-2 §8.6.5.5 Table 65; ADRs 1979, 1990, 2021.

## The gap

Part 2 names four ICC specifications, every one an edition of ICC.1. A header version of 5 or more
names ICC.2's iccMAX, and the validator fails that profile. The row was refused by name: replacing
the profile recolours, and the alternate puts a device space where a managed one was. No held
document reaches it. Two witnesses are planted, the shipped sRGB profile with its major version
set to 5, and the same with its connection space zeroed, which this reader does not draw through.
veraPDF 1.30.3 fails both at 6.2.4.2 test 1.

## Decision

1. **What the page showed decides.** A profile this reader does not draw through was drawn in its
   Table 65 alternate, the `Alternate` entry or else the device space of `N`. Writing that alternate
   where the array was is ADR 1990's statement, `profile-alternate-written`, with its own sentence
   for this row. It carries the same refusals (a `Default` space entry, no alternate and no `N`) and
   the same output intent condition.
2. **One route over both part 2 rows.** `Reading::failed_of` gives every part 2 reading whose row
   failed. `Alternates::of` prepares one map over all of them, so a profile both rows fail is
   written once, and the intent licenses every family written.
3. **Drawn through: refused by name.** The alternate would move every colour the reader drew
   through the profile, so it is refused. ADR 2021 restates a version 5 header on a destination
   profile written in ICC.1:1998-09's types as 2.2.0. The same restatement for an `ICCBased`
   space's profile is the next step. It needs this row routed to two rewrites by what the
   preparation found, as `CONDITIONAL` does for other rows.

## Measured

The undrawn witness converts at 2b with no profile, and veraPDF 1.30.3 calls the output PASS. The
drawn witness is refused at the row, by the new sentence. Before this change both were refused at
the row.
