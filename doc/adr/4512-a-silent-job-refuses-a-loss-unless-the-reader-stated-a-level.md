# 4512 — A silent job refuses a loss unless the reader stated a level

Session 2531. Status: **accepted**. Builds ADR 4337 point 5; RFC 0017 §4.2 and §4.3; ADR 4340
check 1.

## Context

ADR 4337 point 5 makes the default for a silent job **refuse**, and the levels `off`, `warn`, `ask`,
`on` the reader's. The losses existed only as sentences among a page's reports.

## Decision

1. **A loss is typed.** `viewer_core::PrintPage::annotations_lost` holds each
   `pdf_model::Unsupported::Annotation` of the print interpretation, worded with page and object;
   `PrintPage::losses()` adds each field whose check 1 verdict `is_loss` (`Missing`, `Different`).
   A clipped field and a repaired appearance are said, and are not losses. The confined protocol's
   `Reply::PrintPage` carries `annotations_lost` beside `fields`.
2. **One decision per job**, `print_job::job::decide(losses, level, mode)`: no loss prints; `off`
   prints and records; `warn` prints and says each; `on` refuses; `ask` asks in `Mode::Dialog` and
   refuses in `Mode::Silent`; **no level stated** asks in a dialog and refuses in a silent job.
3. The explicit flag is RFC 0017 §4.2's `--restrictions`; `print_xps_read_back` takes it as
   `--restrictions=off|warn|ask|on`, refuses with status 5 (4 at `on`) naming each loss, and says
   each loss it printed with.

## Consequences

`print-windows`' silent mode calls `decide` before the Print Document Package API sees a byte.
