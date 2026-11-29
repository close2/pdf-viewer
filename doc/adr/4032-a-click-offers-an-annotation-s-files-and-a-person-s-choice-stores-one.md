# 4032 — A click offers an annotation's files, and a person's choice stores one

Session 2382. Status: **accepted**. Context: review 2378 finding A02; review 2316 finding R07;
ADRs 0295, 1065, 2399, 0803; ISO 32000-2 §12.5.6.15, §14.13.9, §7.6.4.2 Table 22 bit 5.

A click on any annotation carrying `/AF` handed every file it names over as `Extraction::Asked`,
and every host wrote them all beside the document — up to 4096 per click. §12.5.6.15 says what
activating does: it "extracts the embedded file and gives the user an opportunity to view it or
store it in the file system". The extraction is the click's; the store is a second act.

So a click's files now cross as `Extraction::Activated`, which `may_write_extracted` refuses with
the sentence naming the files panel, and `Query::Attachments` lists every file the page in view
carries — §12.5.6.15's `/FS`, every subtype's `/AF`, the rich media assets — so the file a person
chooses there comes back as `Command::Extract`, `Extraction::Asked`. The bytes still cross on the
click, which keeps the two owner audit tests that pin the click's extraction
(`file_attachment_annotation_audit`, `annotation_associated_files_audit`) as they stand; ADR 1065's
reading of `/AF` as every subtype's associated object is unchanged.

**The level**: a person's `Command::Extract` now asks `Operation::Extract`, as a copy and the batch
tool's `attachments save` do (ADR 0803) — `on` refuses, `warn` hands over and says why, `ask` holds
the row's key (`Held::Extract`) for the answer. A URI's `ef` is not asked here: its level is the
host's `embedded_documents` (ADR 1331).

**Not built**: a typed offer event and a dialogue. The offer is the sentence and the panel row;
an `Event::Offered` would cross the confined protocol, the C ABI and four hosts for a choice the
panel already gives.

Test: `viewer-core/tests/attachment_offers.rs`.
