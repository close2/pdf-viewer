# 4903 — A print job's placement reaches the C ABI by the executable's own words

Session 2587. Status: **accepted**. RFC 0017 sections 4.1 and 4.2; ADRs 4586, 4869, 4870.

## Context

ADRs 4869 and 4870 gave `quorra-print` `--scale`, `--n-up`, `--collate`, `--tray` and
`--paper=auto`, and `print_windows::job::PrintJob` a setter for each; `viewer-ffi`'s
`quorra_print_job_*` (ADR 4586) had none. The existing text settings (`set_pages`, `set_paper`)
take the option's own words, and numeric ones (`set_duplex`) a `QUORRA_*` constant.

## Decision

1. **Four entry points, each the option's word**: `quorra_print_job_set_scale` (`actual`,
   `shrink`, `fit`), `quorra_print_job_set_n_up` (1, 2, 4; 0 is one), `quorra_print_job_set_collate`
   (`collated`, `uncollated`) and `quorra_print_job_set_tray` (`auto`, `manual`, `cassette`,
   `tractor`, `sheet-feeder`). A null string gives each back to its source (Table 147, the queue),
   as the header already says of every setting, and another word is `QUORRA_OUT_OF_RANGE` with the
   setting unchanged. Words rather than new constants: the header gains no enumeration to keep in
   step, and a caller reads one list, `quorra-print --help`'s.
2. **Collation is a word, not a `bool`**, because the job's setting has three states — collated,
   uncollated, the queue's — and a `bool` setter could not give it back.
3. **`--paper=auto` is `quorra_print_job_set_paper(job, "auto")`**, not an entry point: it is one
   option on the command line, and a name and `auto` replace each other there and here.
4. **One reader for each word**: `print_windows::job::scaling_named`, `tray_named` and
   `pages_per_sheet`, which the executable's option parser now calls as well.

## Consequences

Both entry-point counts (`unsafe_position.rs`, `header_and_library_agree.rs`) rise by four; the C#
interop declares the four; `c/print_a_job.c` refuses one wrong word for each, runs a job two to a
Letter sheet at `fit`, collated, from the cassette, and one with each page's own paper, and the
test reads each setting back from the job's report.
