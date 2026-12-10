# 5822 — The version survey keeps each key's links and gates, looked up once per walk

Session 2702. Status: **accepted**.
Context: `CLAUDE.md` principle 2 and the rule on the tension between 2 and 4; ADR 4773 (the
survey); ADR 5774 (the validator's cost and its command).

## Context

ADR 5774 left `govdocs1-error-pdfs/error_set_1/499039.pdf` as the dearest file, with 3 s in the
version survey. That figure was taken at eight threads. Read again with one thread on this machine
(`corpus_cost --threads 1`), the stage costs 0.5 s; under the load of eight conversions beside it,
0.9–1.6 s. The premise's number did not hold; the file is still the place the walk's cost shows.

## What the profile showed

`perf record --call-graph dwarf` of `examples/version_survey` on the file (70 441 visits): the walk
was about half the samples, and of it the largest part was not reading the file but reading the
model. For every entry it followed, `follow` looked each linked type up by name
(`pdf_spec::object`, a binary search of string compares), and for each link it asked
`pdf_spec::gated`, after allocating the key's text, for the key's gated row: another binary search.
`memcmp` alone was 21 % of the samples. All of it is a function of the owner's definition, the key's
definition and the value's shape, which are `static` and few, while the entries are many.

## Decision

`Walk` keeps two maps for one walk, keyed by the definitions' addresses: each key's gated row
(`gates`), and each (type, key, shape) triple's candidate types with their gating (`links`).
`follow` computes a triple's candidates once and clones the short list after. Nothing about what
is read, in what order, or what is reported changes; `Walk::candidates`'s comment cites
this record.

A second change was measured and **not** kept: keeping each type's scorable keys for `score`
(skipping keys that can neither be required nor match a name). It saved 2 % of the file's
instructions, which does not pay for a third cache.

## Measurements

- **Same answer**: `examples/version_survey` over `doc/veraPDF-corpus` and `doc/corpora` (3 445
  lines) prints byte-identical output before and after.
- **Instructions** (`perf stat -e instructions:u`, the example on the file, which also opens it and
  runs the content survey for inline images): 3.78 G → 2.65 G; the 1.13 G removed are the walk's.
- **Time**, `corpus_cost --threads 1`, three runs each, the version survey stage: 0.5 s, 0.5 s,
  0.5 s before; 0.3 s, 0.2 s, 0.4 s after. The whole population through the example: 19.1 s → 17.5 s.

## Consequences

What the walk still pays for on this file is first-touch parsing (`Document::get` → `parse_plain_at`,
about an eighth) and `choose`'s scoring of several candidate types per value. The file's dearest
stage overall is the content survey (3.3–4.4 s single-threaded of 31 s across six targets); the
other 27 s are spread over many rows at 0.5–1.2 s each, which is shared work to read next.
