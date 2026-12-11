# 6389 — The rulings against the veraPDF corpus, read again against their clauses

Session 2773. Status: **accepted**; the second item it owes lane 4 is ADR 6534. Context: `CLAUDE.md` principle 5 ("the corpus is wrong" is a claim
about the specification, and it decays); ADR 3581 (an agreed erratum is the standard); ADRs 5856 and
5859. Code: `crates/pdf-archive/tests/corpus.rs`'s `ADJUDICATED`, `adjudicated` and
`unreached_rulings`. Tests: `every_ruling_names_a_swept_folder_and_one_witness`,
`a_ruling_no_disagreement_reached_is_named`.

## Context

Twelve witnesses were ruled `SpecAgainstTheCorpus`. Each was read again against the clause and the
edition of ISO 32000 its part binds — ISO 32000-1:2008 for part 2, ISO 32000-2 for part 4 — with the
agreed errata held in `doc/errata` and TechNote 0010's resolutions. ISO 19005 and ISO 32000-1 are
cited by section and paraphrased here; ISO 32000-2 is quoted.

The table was keyed by file name alone, and the parts' folders reuse a test number for different
tests: `PDF_A-2b`'s `6-2-5-t05-fail-a` sets a rendering intent of `/Custom`, `PDF_A-4`'s is a
halftone, and the part 4 ruling settled the part 2 witness, which this crate fails under section
6.2.6. A ruling is now keyed by folder and name.

## Decision

| witness | deciding text | verdict |
|---|---|---|
| 2b `6-2-5-t03-fail-b` | part 2 section 6.2.5 permits a halftone's `TransferFunction` only as ISO 32000-1 requires; ISO 32000-1 10.5.5.6 names Red, Green and Blue among the primary colour components, and Tables 130 to 133 require the entry only of a nonprimary or nonstandard primary one. ISO 32000-2 §10.6.5.6 keeps the list ("Primary colour components for the standard native device colour spaces"), and errata #310 and #311 leave it | kept; the sentence now cites the edition part 2 binds |
| 2b `6-6-2-3-3-t05-pass-a` | part 2 section 6.6.2.3.2's last sentence requires every field the tables of section 6.6.2.3.3 describe; Table 3 lists `pdfaSchema:property`; A029 relieves `valueType` and `field` only. The outline's TWG view is in no ISO resolution and no agreed erratum (#578 asks about value types) | kept |
| 4 `6-2-5-t05-fail-a`, `-b`, `-c` | erratum #314, ISO approved, removes part 4's `TransferFunction` sentence | kept |
| 2b `6-2-11-5-t01-fail-c` | failed under section 5.1: part 2's clause 5 binds every requirement of ISO 32000-1, whose `d0` entry requires the width to be consistent with `Widths` (ADR 5856) | **not a disagreement**: the corpus's verdict under the clause that states the rule, `elsewhere` in the sweep; the ruling's "part 2 states no Type 3 rule" was false since ADR 5856 and is gone |
| 2u `6-2-11-7-2-t01-fail-f` | part 2 section 6.2.11.7.2's third exemption names a Type 0 font whose descendant uses Adobe-Japan1; no erratum or TechNote item narrows it | kept; the file is failed here under section 6.2.11.3.1 for its supplements (erratum #77, ADR 3582) |
| 4 `6-7-5-t01-pass-b`, `-c` | part 4 section 6.7.5 requires `action` and `when` of each recorded action and recommends `parameters`; A021 names parts 2 and 3 alone, and part 4 made `parameters` — A021's objection — a recommendation while keeping the two | kept |
| 2b `6-6-4-t01-pass-b` | part 2 section 6.6.4 states the identifier's form for a file that conforms to a version an amendment defines, and says the identification values do not by themselves determine conformance | **`AmbiguousSoTheirs`**: whether stating `pdfaid:amd` brings a file under the form sentence is undecided; veraPDF's reading (the file passes) is adopted |
| 4e `6-2-4-3-t02-fail-a` | part 4 section 6.2.4.3 permits `DeviceRGB` only with a `DefaultRGB` set where it is used, an RGB blending space, or an RGB output intent; Table 311 makes the key "The RGB colour space in which the 3D artwork's colour values are encoded", and erratum #18, ISO approved, adds "If the name is DeviceRGB and the page where the annotation referencing the 3D stream is used has a DefaultRGB color space, then the DefaultRGB color space shall be used (see 8.6.5.6 Default colour spaces)." Annex B.2.3 binds a processor that colour-manages 3D artwork and exempts no file | **`SpecAgainstUs`**; ADR 5859 item 5 is superseded |
| 2b `6-6-2-3-1-t07-pass-m` | part 2 names the September 2005 XMP edition, whose `xmp:Rating` is a closed choice of Integer (ADRs 1991, 2020); A020 judges a value by its type | kept |

**Owed to lane 4, not built here**, because each row's change needs the converter's answer with it
(ADR 6326):

1. `graphics/device-rgb-needs-a-default-a-blending-space-or-an-rgb-output-intent` reaches a 3D
   stream's `/ColorSpace /DeviceRGB`, with the page of the annotation that references the stream for
   its `DefaultRGB` and the output intent in force there; the converter answers that site.
2. `metadata/identification-amendment-form` stops judging a stated `pdfaid:amd` or `pdfaid:corr` at
   part 2 (one sentence shape for both), and the converter's cut through
   `malformed_amendment_identifiers` goes with it.

A sweep now names each ruling no disagreement reached, so a witness that comes to agree — when one of
these rows is built — shows its ruling for removal instead of carrying it silently.

## Consequences

Nine rulings kept, one ambiguous, one against this crate, one retired as no disagreement. Two
witnesses that were counted `settled` are counted `elsewhere`. The part 2 halftone ruling and ADR
5859 item 1 rest on ISO 32000-1, whose list is the same as ISO 32000-2's.
