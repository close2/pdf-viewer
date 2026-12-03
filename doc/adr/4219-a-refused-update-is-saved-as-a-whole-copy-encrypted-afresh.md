# 4219 — A refused update is saved as a whole copy encrypted afresh under the same handler

Session 2446. Status: **implemented**. Context: ADR 4172 (the refusal), record 2439's "Not built"
paragraph, ADR 1161 (`Protect`), ADR 3971 (the permanent identifier); ISO 32000-2 §7.5.6,
§7.6.4.3.2 Algorithm 2, §7.6.4.4.3 Algorithm 4, §7.6.4.4.4 Algorithm 5, §7.6.4.4.2 Algorithm 3,
Table 15, §14.4.

## Context

ADR 4172 refuses §7.5.6's update into a file encrypted at revision 2, 3 or 4 whose trailer states
no `/ID`, and named a copy written whole as the save that can be made. Record 2439 found no way to
build it: `pdf-transform` depends on `viewer-core`, so the core cannot call `Protect`, and the edit
log lives in the core's view, so no host can run a transform over it.

## Decision

- **`pdf_syntax::write::fresh_copy`** takes what `incremental_update_extending` takes (replacements
  and new objects in the source's numbering, freed objects, trailer additions) and writes the
  closure of `/Root` and `/Info` with each edit standing in for its object. A freed object is
  written by nobody, and a reference to it is §7.3.10's null.
- **The closure walk moved down** from `pdf-transform`'s optimise into `pdf_syntax::serialize`
  (`copy_closure_with`, `place_edits`, a `Substitute` trait the lossy image pass implements).
  Optimise and the fresh copy share one walk. An edit naming an object the source does not hold is
  reached, so §7.5.6's new objects cross as well.
- **The same handler, not revision 6.** A new first identifier is Table 15's sixteen bytes (the
  source's where it states one, else drawn from the caller's `Entropy`). At revisions 2 to 4,
  Algorithm 2 derives the file key anew from it, and Algorithm 4 or 5 the `/U` that checks it.
  Algorithm 3's `/O` reads no identifier and is kept, so the user password and the owner password
  both still open the copy. Revisions 5 and 6 and the public-key handler read no identifier and keep
  their key. The padded user password Algorithm 2 hashed is kept beside the key (`crypt::Legacy`).
  Where the owner password opened the file, that is the password Algorithm 7 unwrapped. It opens
  nothing that the key it derives does not already open.
- Re-encrypting at revision 6 was rejected. It needs both passwords again: nothing in an opened
  document yields them (ADR 1161). It would also change what a reader of the copy is asked for.

## Consequences

Every producer stream crosses as the plaintext the source holds, encrypted under the number it is
written at. A stream whose `/Crypt` stage names a filter of its own loses the stage
(`carried_stream_dictionary`) and takes the default `/StmF`. A public-key filter holding a key of
its own is refused by name (`FreshCopyError::Handler`). A signed source's signatures no longer cover
the copy's bytes. `FreshCopy::signed` says so, and the core reports it.

Owner decision: the owner's `doc/questions/A1635` (option 3 of Q1635) keeps this copy as the one-press default and offers revision 6 beside it in the same question, labelled by cipher; ADR 4331 builds it.
