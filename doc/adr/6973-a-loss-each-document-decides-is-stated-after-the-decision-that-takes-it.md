# 6973 — A loss each document decides is stated after the decision that takes it

Session 2846. Status: **accepted and built**. Context: ADRs 1209, 1257, 3995, 6949. Clauses: ISO
19005-2 and ISO 19005-4 sections 5.1, 6.2.4.3, 6.2.7.1, 6.2.11.2 and 6.3.3 at the rows
listed below (paraphrased, ADR 0187). Code: `crates/pdf-archive-convert/src/config.rs`
(`stated_by_its_decision`), `src/config/steps.rs` (`statement_hands_on`), `src/lib.rs`
(`prepared_after_the_stated_decisions`, `losses_decided_per_document`, `decision_for`,
`unstated`), `src/prepare.rs` (`Provenance::decided`), `src/prepare/appended_pages.rs`
(`stated_requirements`). Tests: three in `tests/archive/per_document_losses.rs`, and the
configuration test in `config.rs`.

## Context

ADR 3995 lists on the appended page every loss a profile's `append-statement` takes, by the
requirement and the places the source failed it at. A row `decision::conditional` answers costs its
loss only where the document, or for `NeedAppearances` the configuration, makes the rewrite costly:
a bare blend mode, an alternate printed differently, a grey the intent moves, a font laid out by this
viewer, an undecodable filter, a damaged stream. Whether it does is read off the preparations, and
the page was composed inside them, before any decision. So the step was passed over for `discard`
(`A_LOSS_DECIDED_PER_DOCUMENT`), and the loss was named only in the report and in `xmpMM:History`.

ADR 6949 named the two ways out: compose the page after the decisions, or work each row's loss out
earlier.

## Decision

**The page is composed after the decisions it lists.** The decisions are taken over a preparation;
where one of these rows takes a loss its profile asked stated, the preparations are made again with
the decided losses known (`Provenance::decided`), and `stated_requirements` gives each such row an
entry as it gives a row whose loss the table fixes: the requirement, the loss this document's
decision took, every place. One path for every entry, and the loss on the page is the decision's,
not a second reading of the file.

Working each row's loss out earlier was the other way. It needs, for each of these rows, a
function from the preparations to the loss, and the decision already is that function: written a
second time beside the page, it could disagree with the decision and nothing would notice. The cost
of the choice is a second preparation for a document that takes such a loss under a profile stating
it; nothing else pays it, and a conversion is no launch path.

The second preparation decides those rows as the first did, because no decision at them reads the
page; before the page lists a row, `unstated` owes it nothing, and after, a page that could not be
composed hands the loss to the row's `discard` with the reason, or refuses where no next step
follows, as at every other row. A row whose decision took no loss in this document is not listed and
owes nothing. `NeedAppearances`, whose loss the configuration decides, takes the same path; no
shipped profile states it.

## Consequences

`state-every-loss` lists, where the document takes them, the losses of
`graphics/no-image-alternates-or-opi`, both appearance-dictionary rows, both grey rows, the part 2
CMYK row, `fonts/simple-font-states-its-widths`, `file-structure/stream-filters-are-standard` and
`conformance/adheres-to-the-base-standard`. The part 2 CMYK row's loss arrives with
`overprint-mode`, which that profile does not grant, so no shipped profile states it yet.
`no-data-loss` names none of these rows and stops at each loss, as before.
