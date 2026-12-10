# 2728 — The authorise-only refusals ranked, and an ordered array of one restated

Lane 4, the PDF/A converter, in `pdf-viewer-lane4` on branch `round-2728` (`main` after 2721).

**The ranking.** The base had not moved the converter since 2721, so its run was reused. 2 632
conversions refuse nothing and stop at a loss nobody authorised. By sources each class alone
stops: `metadata/properties-use-known-schemas` 463 (part 2 only), annotation flags 56, the embedded
file at 4 46 and at 2 34, language identifiers 26 and 15, launch and multimedia actions 28,
appearance states 22, the 32000-1 subtype 22, image interpolation 20, container fields 18.

**The largest class, read to its clause (ADR 6029).** Each of the 463 was converted with the loss
authorised, and every removed property read from the report. Every one is a *predefined* schema's
property in a value form its schema does not define; none is in an undescribed namespace. So the
brief's route, a description in an embedded extension schema, does not reach them. The container
is for extension schemas, and describing Dublin Core as one would give a property two definitions.
442 sources are veraPDF fixtures and 21 are real files, in two patterns: old Acrobat packets
stating `xapMM:VersionID` and `dc:subject` as one-item sequences, and `dc:creator` or `dc:title`
stated as text.

**Built: an ordered array of one item, where the schema defines an unordered one, is restated as
`rdf:Bag`.** ISO 16684-1 section 6.3 gives an unordered array's order no meaning, and one item has
none to lose: ADR 4610's argument the other way. `Rewrite::OneItemArrayUnordered` uses
`pdf_model::xmp::seq_as_bag` only where every statement of the property is such an array, and
keeps it only where the read-back passes. The test
`an_ordered_subject_of_one_is_restated_as_unordered_and_nothing_is_lost` failed first, with the
branch disabled, as `Unauthorised`. **Sources moved from refused to written: 1**, `6-6-2-3-1-t13-fail-l`
at 2b, which our validator and veraPDF 1.30.3 pass. Eight more state `dc:subject` as a sequence of
three, and keep the removal. Eleven Acrobat files now lose only `VersionID`, not two properties.

**The loss stands for the rest**, by ADR 6029. A one-item array where the schema defines text
(231 sources, 12 real) is a change of form no held clause defines: Q2229, recommending the refusal
stay. Text where the schema defines an array or a language alternative (41, 8 real) would state a
count or an `x-default` the producer never wrote. **Ledger:** no row touched, as ISO 19005's
clauses are not the ledger's.

**Gates.** One `final.sh` over `-p pdf-archive-convert`: fmt 0, clippy 0, Windows lint 0, bins 0,
nextest 0 (1138 passed, 24 skipped; none against the manifest), `archive_corpus` 0, rustdoc 0, conformance 0 (531).

**Left, in order.** (1) Q2229's answer: up to 231 sources at part 2. (2) Lexical restatements by
ADR 4717's argument (`8.0` for an integer; veraPDF fixtures). (3) Annotation flags (56) on.
