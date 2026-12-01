# 4201 — The focused document's revocation locations are a query, and what was fetched is a command

Session 2441. Status: **accepted**. Context: ADR 4197 (step 3), ADR 2624 (the policy copy beside the
document), ADR 2936 (`Query::TrustedListReferences`), `doc/ui-boundary.md`.

## Decision

- **`Query::RevocationLocations`** answers `&[revocation::wanted::Wanted]`: each certificate on a
  signer's validated path whose status is not good, with its distribution points and OCSP GET URLs.
  A question, not an event, for `TrustedListReferences`' reason and one more: a document never
  starts a fetch, so nothing is raised when it opens; a host asks when the reader acts. It is
  computed with the report's wording (`notes::About::revocation`), once per wording.
- **`Command::RevocationMaterial { document, url, material }`** hands back what a server answered.
  The URL must be one the document's certificates name, or one already answered; which list it
  came from decides whether it is read as a CRL or an OCSP response, so the host says nothing
  about what it fetched. At most one answer per location, a second replacing the first. Anything
  else is said and not kept.
- **Kept beside the document** (`Open::revocation_fetched`), never written into it; saving a DSS is
  a separate verb. Absorbed into the material every verdict on the document is asked under, where
  a CRL is verified under its issuer's key and a response under its responder's, exactly as stored
  material. The report says the material was read beside the document's own and names each URL,
  and the closing paragraph's "from nothing else" gains the exception.
- **Crossing the confined boundary**: the query, its answer and the command each have a tag in
  `viewer-confined`'s protocol; the C ABI answers the query flattened to URLs
  (`quorra_revocation_locations`, `quorra_revocation_location`) and takes the command as
  `quorra_revocation_material`.

## Consequences

A wording now validates each signer's path once more, at the reader's clock, to name locations;
that is off the launch path (the report is deferred) and only where an anchor was named.
