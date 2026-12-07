# 4861 — The PDF/UA identification is spelled `pdfuaid`, and part 2's revision is 2024

Session 2582. Status: **accepted**. ISO 14289-1 clause 5; ISO 14289-2 clause 5; ISO 16684-1.

## Context

Both parts' clause 5: "The required schema namespace prefix is pdfuaid." Part 2: "The value of
pdfuaid:rev shall be the four digits of the year of publication or revision." The check read the
claim by namespace, whatever the prefix, and part 2's revision as any four digits. veraPDF fails
part 1's 5-t03/-t04/-t05-fail-a and part 2's 5-t03/-t04-fail-a (`pdfuaia:`, `pdfuadd:`) and part
2's 5-t05-fail-b (`rev="2018"`), and the check passed all six.

## Decision

- `Claim` still reads the identification by namespace: a prefix is not a name, and the claim is
  what the packet states. Beside it, `pdfua::identification_prefixes` reads the packet with
  `Xmp::parse_detail`, which keeps each property's prefix, and reports every `part`, `rev`, `amd`
  or `corr` in the PDF/UA namespace spelled otherwise (`Unmet::IdentificationPrefix`). ISO 16684-1
  lets a standard require a prefix, as ISO 19005-2 section 6.6.2.2 does.
- Part 2's `rev` must be `2024` (`PART_2_REVISION`), the year ISO 14289-2 was published; no
  revision has been. A later revision is a document this reading has not read, refused as an
  unknown part is; a year no edition carries names nothing. Part 1 has no `rev`.

## Consequences

The six inputs leave the list of veraPDF fails the check passes. The test fixtures spell
`pdfuaid`, and one keeps `ua:` to show the claim is still read through another prefix.
