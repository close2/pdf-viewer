# 6622 — A kept clip no `AF` array names owes no media type

Session 2802. Status: **accepted**; no code changes. The row is `embedded-files/associated-file-media-type`
(`crates/pdf-archive/src/table/document_level.rs`, `associated_file_media_type`), pinned by
`only_an_associated_files_media_type_is_judged`. Context: ADR 6574, whose round left this. Clauses: ISO 19005-4
section 6.9 and Annex A.2; ISO 19005-2 section 6.8; ISO 32000-2 §7.11.4 (Table 44), §14.13.1 and §14.13.2;
`pdf-association/pdf-issues` #385.

## The disagreement

ADR 6574's QuickTime source, from the Cabinet of Horrors, converted at 4f with `keep-media = "attach"`: the output
files the removed Screen annotation's clip in the `/EmbeddedFiles` tree as the producer's own specification
(`/AFRelationship /Unspecified`, `/F`, `/UF`, `/EF`), whose stream states `/DL` and `/Params` and no `/Subtype`, and
no `/AF` array in the file names it (read with qpdf). This tree's validator says it conforms at 4f; veraPDF 1.30.3
fails it at its rule 6.9-1 and nothing else. The AVI source's clip states `/Subtype /video#2fx-msvideo`, and both
validators pass that output.

## Reading

**Which object carries the media type, and is the clip one.** Part 4's section 6.9 asks, of every embedded file
where the name dictionary holds `/EmbeddedFiles`, that it conform to a part of ISO 19005, that its specification
state `AFRelationship`, `F` and `UF`, and that it should state `Desc`; Annex A.2 asks a 4f file for the tree and
lets its files be of any type (all paraphrased). Neither names a media type, and the printed SRPS ISO 19005-4:2023
text agrees with `doc/pdfa/`; part 2's section 6.8 names none either. The requirement binds through the base
standard, as the row's comment and `coverage.rs` already say. Table 44 makes the embedded file stream's `Subtype`
"required in the case of an embedded file stream used as an associated file", and §14.13.2's sentence stands in
the paragraph that opens "When using an embedded file stream as an associated file":

> The embedded file stream dictionary shall include a valid MIME type value for the Subtype key.

§14.13.1 makes an object's `AF` array what connects a specification to it, and asks that such a specification
*should* include `AFRelationship`; the key part 4 requires of every embedded file therefore describes a
relationship without making one. The clip's stream is not used as an associated file. **Ours stands.**

**veraPDF's rule**, the same in its `PDFA-4` and `PDFA-4F` profiles: object `EmbeddedFile`, description "The
embedded file stream dictionary shall include a valid MIME type value for the Subtype key. If the MIME type is not
known, the value "application/octet-stream" shall be used", test
`Subtype != null && /^[-\w+\.]+\/[-\w+\.]+$/.test(Subtype)`, reference "ISO 32000-2:2020" clause "14.13.2". It
holds every embedded file stream to §14.13.2's sentence and drops the paragraph's condition and Table 44's. On the
printed texts **veraPDF is wrong**, and the converter is owed nothing: it writes what they require.

## When this is read again

pdf-issues #385 is open. Its opening post quotes a draft of part 4's dated revision that adds a media type to each
embedded file's specification, and the PDF/A TWG has said that draft addresses it; no final text exists. ADR 3581
lets an agreed erratum govern, and this is neither agreed nor published. **The trigger**: the dated revision of
ISO 19005-4 published, or #385 closed with agreed text — then the row's population is read again, and the
converter's kept clip with it.
