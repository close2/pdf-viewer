# 4925 — The read-back names a field by whatever holds its name, and writes out a lost field's only

Session 2590. Status: **accepted**. Review 2496's B01; the owner's A1744; ADRs 4428, 4693, 4761;
ISO 32000-2 §12.7.4.2.

## Context

ADR 4761 left one caller reading a print verdict's field name as text: the Windows read-back
(`print-windows`'s `job::steps::text_lost`, and `viewer-core`'s test and example beside it) hands
each printed text field to `print_job::check::text_kept` as a `FieldText` whose `name` was a
`&str`, which `NameOnPaper`'s `Deref` wrote out — every field's §12.7.4.2 name, on review 2496's
B01 chain (4096 fields, each `/T` one 64 KiB string) about 512 GiB, before anything was compared.
The witness (`viewer-core` `tests/hostile_read_back.rs`) was refused a 4 MiB allocation at its
64 MiB ceiling.

## Decision

1. **`FieldText::name` is a `&dyn Display + Sync`**, and `text_kept` writes it out into
   `TextLost::field` for a field whose text was lost and for no other. The brief named
   `&QualifiedName`; the `Display` keeps `print-job` free of `pdf-model` — the crate map's "no
   document type" — and costs the same: `NameOnPaper` is the field tree's link and its `Display`
   walks the links. A name a caller holds as text is a `Display` as well.
2. **`NameOnPaper` loses its `Deref` and its `OnceLock`.** With no reader of the name as text left,
   the cache would only hide a caller that writes names out per field; a name is written out
   where it is displayed (`FieldOnPaper::sentence`, a loss) and compared through `PartialEq<str>`,
   which walks the links.

## Consequences

The witness checks all 4096 fields with one lost, names the lost one in full (a mebibyte, sixteen
levels deep) and peaks at 13.6 MB in 0.26 s. A test that sorted verdicts by their names as `&str`
now writes each out first, as a person shown them would.
