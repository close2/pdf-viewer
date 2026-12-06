# 4773 — A survey reads what a file holds past ISO 32000-1, typed by the model's links

Session 2571. Status: **accepted**, built in `pdf-archive` (`version_survey`) and `pdf-spec`
(`items`, `gated`, `GATED`). Context: ADR 4718's prerequisite; ISO 19005-2 sections 5.1 and 6.1.2;
ISO 32000-2 §7.5.5, §7.9.6, §7.9.7, Table 91 and Annex A; ADR 0003 (the Arlington tables).

## Context

ADR 4718 decided how a PDF 2.0 source reaches PDF/A-2 and built nothing, because every step rests
on one sentence the converter could not make: *nothing else in this file is PDF 2.0's*. Its census
made it once in Python. `pdf-spec` compiles the Arlington model, but no crate resolved a document's
objects against it (the `file-structure` row on deprecated features says so).

## Decision

1. **One walk from the trailer, typed by the `Link` column.** The trailer is read as `FileTrailer`
   (§7.5.5 makes it the entry point) and every value is read as the type its key links to. Where a
   key links to several types, a candidate is ruled out by a name its type does not list for that
   key (`/Subtype /Link` rules out `AnnotText`); of the rest, those whose always-required keys are
   present and with most names matched win; an array is matched by its first two elements, a name
   against its position's values and a dictionary against its position's links, which is what
   tells §12.3.2.2's page destination from its structure destination. **Where that leaves several,
   the value is read as each**: a survey that misses a PDF 2.0 key lets `%PDF-1.7` be written over
   it, one that over-reports costs a refusal.
2. **What is reported** (`Construct`): a key whose `SinceVersion` is past 1.7 in the type read; a
   name the model lists for an older key only from 2.0; an object reached through a link gated on
   2.0; an inline image's `/Length`. Inside a reported construct nothing more is reported (every
   key of a namespace dictionary is 2.0's, and `/Namespaces` said so), and the "inside" flag is part
   of what an indirect object is remembered as read as, so an object met first inside a construct
   and then from an ordinary place is still read.
3. **The gates come from the model's `latest` revision.** The `2.0` directory the tables are built
   from writes `EncryptedPayload` where `latest` writes `fn:SinceVersion(2.0,EncryptedPayload)`;
   nineteen values and ninety-four links of keys older than 2.0 are gated only there (`/Tabs /A`,
   `/CFM /AESV3`, `Dest0StructArray`). The generator reads those predicates alone into `GATED`,
   leaving the tables the 2.0 model's; switching the tables to `latest` would need new type-column
   predicate shapes (`fn:SinceVersion(1.3,dictionary)`) and is not this decision. The generator
   also keeps a link item's predicate whole (it split `fn:SinceVersion(1.4,X)` at its comma), and
   `pdf_spec::items` reads an item through its wrappers.
4. **Cycles** end because an indirect object is read once per type (and inside-flag) it is read
   as; a direct value belongs to its holder. **Name and number trees** are walked node by node, each
   leaf value read as the tree's links. **The budget** is `VISITS` reads (four million); a walk past
   it is incomplete, and an incomplete survey vouches for nothing.
5. **Content streams.** ISO 32000-2 Annex A lists the same seventy-three operators ISO 32000-1's
   does and marks none PDF 2.0's (compared operator by operator from `doc/md/`), so no operator is
   reported. Table 91's `Length` (`L`) is "(PDF 2.0)", and the content survey already reads every
   inline image, so its product is read rather than the content walked twice.
6. **Not read**: a key the type does not define (ISO 32000-1 does not forbid one), an extension's
   key or value, and a property list a content stream writes inline (no object, and the model types
   none).

## Evidence

Over the 138 PDF/UA samples whose header is `%PDF-2.0` (`examples/version_survey.rs`): `/Namespaces`
and `/NS` in 136, `ActionGoTo /SD` in 2, a structure destination (`Dest0StructArray`) in 2,
`StructElem /AF` in 1, `FileSpecification /Thumb` in 1, and one file with nothing. ADR 4718's
census did not report the last four kinds; the largest sample read in 4448 visits over 1836
objects.

## Rejected

- **Reading the header.** Section 5.1 says the version number decides nothing; the survey exists
  because the header cannot answer the question.
- **Typing an ambiguous value by the first candidate** (the census's choice): it mis-types the
  value whenever the first candidate is the wrong one, and a mis-typed value is read for the wrong
  keys, in the direction this survey may not err.
