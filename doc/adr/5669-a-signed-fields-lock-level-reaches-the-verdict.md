# 5669 — A signed field's `/Lock` level reaches the verdict

Session 2683. Status: **accepted**.
Context: ISO 32000-2 §12.7.5.5 Table 236; review 2387 Y30; ADR 1156 (the entry binds this program as
a writer), ADR 3937 (the verdict withholds the word for a later change), ADR 4058 (a level is read
from the revision the signature signed).

## Context

Table 236's `/P` states, for each of its three values, what a change after the signature does to
it: "any change to the document shall invalidate the signature" (1), "other changes shall invalidate
the signature" (2 and 3), and "\[t]he new permission applies to any incremental changes to the
document following the signature of which this key is part". ADR 1156 read the entry as a
permission this program owes when it writes an update, and `field_lock_permissions` carried it to
`pdf_model::restriction` only. The verdict never asked it: an approval signature whose field locked
the document at 1, followed by an update drawing on a page, was called *locally valid*.

## Decision

1. `pdf_signature::signature::field_lock_of` reads the level one signature's own field states. Read
   from the revision the signature signed — and from the current file only where that revision
   states none, ADR 4058's rule for `/DocMDP` and for its reason.
2. A level greater than one already in effect is `None`: the entry says such a number "is ignored".
   In the signed revision every other signed field and the `/DocMDP` certification are earlier than
   this signature, so the least of their levels is what is in effect. The earlier signature that set
   the stricter level is judged by its own.
3. The changes after signing are ranked by `Comparison::rank`, Table 257's ranking: the three values
   name the same operations, and the printed Table 236 lacks Table 257's carve-out for an update
   holding only DSS or document-timestamp data, which errata issue #131 (labelled *ISO approved*,
   `doc/errata-read.md`'s §12.7.5.5 row) adds to this entry in Table 257's words. The corrected text
   governs (ADR 3581), so the one ranking serves both tables and an LTV update after a lock is
   disregarded as it is after a certification.
4. `verdict::binding::Transform::FieldLock` is the fourth transform `Later` names, asked after
   `/DocMDP` and before `/UR3` and `FieldMDP`, and `notes.rs` says the ranking as its own sentence.

## Consequences

- `signature_binding::a_change_a_signed_fields_lock_does_not_permit_withholds_the_word` fails on the
  tree before this change (the report said "signature is locally valid") and passes after it; its
  control states the lock without `/P`, whose absence "shall result in no effect on signature
  validation rules", and keeps the word.
- No curated corpus document states a signed `/Lock` (`field_locks`' own count); the crawl's 28 that
  state Table 236's `/P` (the §12.7.5.5 ledger row) now have it asked of their signatures.
