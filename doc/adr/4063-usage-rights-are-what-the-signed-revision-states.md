# 4063 — Usage rights are what the signed revision states

Session 2406. Status: **accepted** and **built**. Context: ADR 4058 (the certification read from
the signed revision), whose Consequences name this as the next hole of the same kind; review 2387
finding Y02. ISO 32000-2 §12.8.1, §12.8.2.3, Table 258, §12.8.6 Table 263. Code:
`pdf_signature::signature::{usage_rights_signatures, usage_rights_of}`, `viewer_core::notes`
(`every_signature`, `Compared::of`).

## Context

§12.8.1 places a usage rights signature's dictionary in the permissions dictionary alone — it
"shall be referenced from the UR3 ( PDF 1.6 ) entry in the permissions dictionary … (not from a
signature field)". `viewer_core::notes` found it, and read its Table 258 rights, from the
*current* catalog's `/Perms`. An incremental update that wrote a catalog without `/Perms` therefore
removed the signature from the report entirely: nothing said it had been there, and the changes
made after it were neither counted nor ranked.

## Decision

- **Found in every revision.** `usage_rights_signatures` reads `/Perms /UR3` from the current
  catalog and then from each earlier revision, newest first, each signature once. An earlier
  revision is the file's prefix up to the `%%EOF` that follows its cross-reference section,
  opened as a document of its own with the current file's limits. A prefix that is not a document,
  or that had to be recovered by scanning, states nothing and is skipped.
- **Ranked against the signed revision's rights.** `usage_rights_of` reads Table 258's
  parameters from the `/UR3` that a given revision's `/Perms` names, where that `/UR3` is the
  signature asked about. `notes` asks it of `Comparison::signed_revision`: the signed range "is
  known to correspond to the state of the document at the time of signing" (§12.8.2.2.2's
  sentence, which §12.8.2.3's second step shares). Where the two states cannot be compared, the
  current catalog's reading stays, and the comparison's refusal already withholds the word.
- The catalog rewritten without `/Perms` is a change after signing like any other, and Table 258
  ranks it.

## Consequences

Each earlier revision costs one cross-reference read, so a file with *n* updates reads
*n*(*n* + 1)/2 sections, within `pdf_syntax`'s section budget. The walk runs where the signature
notes run, off the launch path. A stream whose bytes happen to spell `%%EOF` between a section and
its trailer would end that revision's prefix early; the prefix is then not a document and that
revision states nothing, which loses a signature only in a file built to hide one that way.
