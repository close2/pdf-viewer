# 4215 — Fetched revocation material is written into the store by an update after the save's own

Session 2445. Status: **accepted**. Context: ADR 4197 (the fetch), ADR 4201 (the material kept
beside the document, "saving a DSS is a separate verb"), ISO 32000-2 §7.5.6, §12.8.4.2, §12.8.4.3;
`CLAUDE.md`'s authoring exclusion (what a user does to an open document is written back by §7.5.6).

## Context

What a host fetched for a signer is read beside the document and lost when it closes. §12.8.4.2
says why it belongs in the file — a signature "may not be successfully verified unless its
collateral validation components are preserved" — and §12.8.4.3 names the place: the catalog's
`/DSS`, whose `/Certs`, `/CRLs` and `/OCSPs` are arrays of indirect references to streams, one DER
encoding each. No writer of it existed: `pdf-signature` reads the store, and `pdf-transform`'s
archive, split and merge carry or drop it.

## Decision

- **`pdf_signature::store_update::extended`** is the one writer, beside the store's reader. It
  keeps every key the store holds — its entries in their order and any `/VRI` — and adds to each
  array the supplied encodings it does not hold byte for byte, each a new unfiltered stream, in one
  `pdf_syntax::write::incremental_update`. A store held in its own object is replaced there; a new
  or direct one is a new object the replaced catalog names. Nothing new is refused (`NothingNew`),
  and a `/DSS` that is not a dictionary is refused rather than overwritten.
- **No `/VRI` is written**: §12.8.4.3 makes them optional and has one record what a processor
  "has used to successfully validate the given signature", which material fetched by URL does not
  by itself establish. The clause's "\[a]ll validation material referenced in VRI entries is
  included in DSS entries too" stays true because nothing is removed. No certificate is added: the
  fetched material is CRLs and responses, and a response carries its responder's certificates.
- **`viewer_core::Command::SaveRevocation`** marks the focused document's fetched material for the
  store and runs `Command::Save`; every save from then on appends the store's update after its own
  (the document reread from what the save wrote), so a later save cannot write a file without what
  the reader once put in it, and §12.8.4.3's "the DSS/VRI update shall be done later than the
  signature update" holds. Nothing fetched, or a read-only tab, is said and marks nothing. A store
  that cannot be extended leaves the save's file and says why.

## Consequences

Reopened, the file answers the status from its own store with nothing fetched, and the signature's
report reads the update as "validation material or a document timestamp (§12.8.4, §12.8.5)", not
as a change to what was signed. The cost is one reparse of the saved file per such save, off the
launch path.
