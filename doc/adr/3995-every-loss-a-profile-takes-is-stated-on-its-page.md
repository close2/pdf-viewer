# 3995 — Every loss a profile takes is stated on its page, and a stated rewrite is not

Session 2357. Status: **accepted**. Context: review 2320 findings L06, L07 and L08; the owner's
answers A706 and A1177 (Q1177, Option 2); ADRs 2536, 2562, 2600, 2638, 2678, 2681, 2917, 3913;
`doc/scope-ratifications.md`'s first authoring amendment.

`append-statement` was a configuration error at every site except about thirteen whose page lists
records of their own, so 23 of `Loss::ALL`'s words could be taken and never stated, whatever a
profile asked; `state-every-loss` promised otherwise in its sentence. Those losses reached the
report and `xmpMM:History`, never the archive's reader.

**The page now states every loss a site takes by the requirement.** The sites with records of
their own keep them. At every other site whose decision table row answers the requirement with one
loss whatever the document holds (`config::stated_by_requirement`), `append-statement` as the
site's first step is built: the page lists the requirement and its clause, its `asks` sentence, the
loss word and its line, and each place the input's verdict names — object, page counted from one,
and the name of what was wrong there, escaped as every name on the page is. Past 32 places the
count of the rest is stated. Every value is the validator's reading of the file or the program's
fixed vocabulary, which is what the amendment admits.

**Why the verdict's places and not the report's removal records.** The page is composed while the
conversion prepares, before the action, annotation, encryption and signature removals run. The
input's verdict is known then, and the removal acts at exactly its places, because a place it left
fails the output's own verdict. Requirements raised in the output and a rebuilt encrypted source's
`no-encryption` are listed with their count. A page that cannot be composed hands the objects to
`discard`, said in the report, as the per-record sites already did (ADR 2591).

**Two kinds of site pass the step over by name.** A site whose loss each document decides
(`decision::conditional`) — the field appearances, the stream filters, the transfer functions, the
overprint mode, the page boundaries — is decided after the page is composed, so the page could not
say whether this document took it. Composing it after the decisions is the next step. And a site
whose answer loses nothing: **A1177** keeps a stated rewrite, ADR 3913's removal of stray XMP
character data among them, off the page, in the report and `xmpMM:History` only.
`state-every-loss.toml` records that choice.

`state-every-loss` now answers the widget-action row and the eight action rows with
`try = ["append-statement", "discard"]` (L07): behaviour the window does not show, which
`as-if-printed` and `as-shown` discard.

**Cost**: a statement page now appears wherever such a profile takes a loss, and the page still
needs an output intent to set its text (Table 51's initial `DeviceGray`), as before.

Tests: `pdf-transform --test archive`'s `every_loss_stated` module, and `config.rs`'s
`every_loss_a_discard_takes_has_a_stated_fate_and_a_stated_rewrite_stays_off_the_page`, whose
population is the decision table.
