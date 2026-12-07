# 4811 — Resources are named under the document, and fonts keep `.odttf`

Session 2575. Status: **accepted**. ADRs 4478, 4549, 4551; review 2572 finding 11.

## Context

Review 2572 left two part-name departures as deliberate under ADR 4551, which argues the fonts'
`fsType` and says nothing of either name. Read again:

- Section 9.1.7.3 step 2: "It is RECOMMENDED that the extension for TrueType fonts be `.odttf` and
  for TrueType collections be `.odttc` \[S2.20]", and the part name "MAY have an arbitrary
  extension" (\[O2.22]). The writer's fonts are CFF OpenType (ADR 4478): the recommendation names
  TrueType's and says nothing of theirs, so `.odttf` is an arbitrary extension the option permits.
  This is not a departure; \[S2.20] is not reached.
- Section 9.1.11: "A resource that is specific to a particular document SHOULD have a part name
  that begins with the three segments `/Documents/n/Resources/`" and one "intended to be shared
  across documents SHOULD begin with the segment `/Resources/` and SHOULD have a final segment that
  is a globally unique identifier" \[S2.27]. A job is one fixed document, so its fonts and images
  are that document's; under `/Resources/` the images, named by index, met neither form.

## Decision

1. Fonts keep `.odttf`, with Table D–4's obfuscated content type by extension.
2. Fonts and images are named under `/Documents/1/Resources/Fonts/` and `.../Images/`
   (`names::RESOURCES`); markup references them by relative path as before (ADR 4549).

## Consequences

The departure ends. Test: `package_parts.rs` `an_image_is_named_under_its_documents_resources`
(failed first). CI's print loop is the Windows reading of the new names.
