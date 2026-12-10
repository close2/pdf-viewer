# 5781 — The converter is reached through its own entry, and reports beside the seam

Session 2697. Status: **accepted**. Context: ADR 5725 (the split, in five steps; this is its
second); ADR 0874 (the policy asked once, through `consult`); ADR 0927 (the conversion's report
is a first-class output); RFC 0002 section 4.5 (the JSON report).

## Context

After ADR 5725's first step the seam named the converter in two places: `Plan::Archive`, which
`run_plan` dispatched to `archive::run`, and `Report::archive`, the conversion's own report carried
as an optional field of every verb's report. Counted with `grep -rn 'Plan::Archive'` and
`grep -rn 'report\.archive'` over `crates`: 35 and 46 uses, in the binary, `viewer-host` and the
converter's tests. The step's constraint is that nothing a caller sees changes — the binary's
output, its JSON and its exit statuses byte for byte.

## Decision

1. **The first half of every verb is one public function, `pdf_transform::open_and_consult`.** It
   opens the sources a run reads and asks the policy of each, once, through `consult`, returning
   the documents and the report the policy's *warn* answers began (`Opened`). `run_plan` calls it,
   and so does the converter: a second copy of the loop would be a second place the policy is
   asked, which is what ADR 0874's "asked once, in one place" forbids.
2. **The converter's entry is `archive::convert`**, which opens the plan's one source through it
   with `ArchivePlan::OPERATION` — Table 22's bit 11, the reading `Plan::operation` gave the
   variant, moved beside the plan it is about — and returns `archive::Converted`: the seam's
   `Report` beside the `Conversion`. A conversion that returns `Ok` always has a conversion, so
   the field is not optional; the `Option` the old field carried stood for "this plan was another
   verb", which the type now says instead.
3. **The JSON keeps its `archive` field** by `Report::to_json_beside(archive)`: the seam writes
   the field's place and `null` for every verb through `to_json`, and `Converted::to_json` writes
   the conversion there. The key is a shape of the output a caller reads, not a dependency.
4. **The binary holds a `Job`** — `Seam(Plan)` or `Archive(ArchivePlan)` — and a `Done` with the
   conversion where there was one; every function that matched `Plan::Archive` matches
   `Job::Archive`. It is the binary's own type because the binary is the one caller that reaches
   both libraries, and ADR 5725's fourth step lifts it above both.
5. **Output protection has no path into the converter.** `apply_protected` refused an archive plan
   given a `Protect`; the converter's entry takes none, so the refusal became unrepresentable in
   the library and the test that held it now holds it where it can still be asked — the command
   line, which refuses `--encrypt-owner-fd` with `archive` as a usage error before any pass.

## Consequences

`pdf-transform`'s public surface gains `open_and_consult`, `Opened` and `Report::to_json_beside`,
and loses `Plan::Archive` and `Report::archive`. The converter's tests read `report.report.refused`
where they read `report.refused`, the price of keeping the two reports apart. Shown byte for byte
by running the binary before and after over the veraPDF corpus (the record names the command and
the count).
