# 4919 — The profiles that take `unmapped-structure-type`, and the key that says so

Session 2589. Status: **accepted**, built in `pdf-transform` (`archive/config.rs`'s
`unmapped_structure_key`) and `doc/profiles/`. Context: ADR 4815; the owner's "elegant remedy
first, else a stated loss"; RFC 0014.

## Context

ADR 4815 made a PDF 2.0 element no mapping brings to an ISO 32000-1 type the loss
`unmapped-structure-type` at 2b and 2u. Only `--authorise` could take it: no profile named it,
and no `[profile]` key could.

## Decision

1. **A `[profile]` key, `unmapped-structure-type`**, as `tagging-of-preserved-marks` is: the loss
   is the header rewrite's and no site's. `discard` takes it, named per type in the report and
   `xmpMM:History`; `append-statement` is an error when the profile is read, because the appended
   page lists no entry for this loss and taking it unstated would break the word; anything else
   leaves the refusal. Level A refuses whatever a profile says.
2. **Per profile, by its sentence.** `as-shown` and `as-if-printed` take it: what goes is a PDF
   1.7 reader's reading of a structure type, which neither a window nor paper carried.
   `refuse-any-loss` and `only-metadata-loss` (a structure loss, not metadata) do not;
   `keep-everything` never discards; `no-data-loss` and `state-every-loss` state each loss on the
   appended page, which cannot carry this one yet, so they leave it refused.

## Left

A statement-page entry for the loss, after which `no-data-loss` and `state-every-loss` answer it
with `append-statement`.
