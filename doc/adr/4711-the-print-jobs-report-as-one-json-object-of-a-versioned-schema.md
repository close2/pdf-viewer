# 4711 — The print job's report as one JSON object of a versioned schema

Session 2560. Status: **accepted**. RFC 0017 section 4.2's `--report json`: "printer, route, DPI,
pages, predicted and sent bytes, every loss and repair by name, and every fallback region with its
page, rectangle, construct and cost".

## Decision

1. **One object a document, on one line of standard output**, and nothing else there: a reader of
   several documents' reports splits them at line ends (JSON Lines). The exit status is unchanged.
2. **The object is `PrintJob::report_json`'s** (`print_windows::job`, written with the workspace's
   `serde_json`), and `quorra-print` adds what only it knows: `document`, `confinement`, `dry_run`
   (`{path, error}` or `null`) and the final `status`, which an unwritten dry-run file makes 7. A
   file that was not read, or a setting the job refused, gives the same keys with the facts only a
   run knows `null` or empty.
3. **The schema** (every key always present):

   | key | type | what |
   |---|---|---|
   | `schema` | string | `quorra-print-report/1` (`REPORT_SCHEMA`) |
   | `status` | integer | RFC 0017 section 4.2's exit status |
   | `stage` | string | `opened`, `chosen`, `asking`, `ready`, `delivered`, `stopped` |
   | `stopped` | string or null | the stop's sentence |
   | `printer` | string or null | the queue the plan names; null for a package the caller takes |
   | `route` | string | `xps`, the one route built |
   | `dpi` | `{value, from}` or null | the fallback resolution and where it came from |
   | `pages` | `{selected, of}` or null | pages printed, and the document's count |
   | `bytes` | `{predicted, sent, max_spool}` | the package as written; what the queue or caller was given (null unless delivered); the budget (ADR 4709) |
   | `losses` | `[{page, sentence}]` | every loss the decision weighed, one-based page |
   | `restrictions` | `[{note, treatment}]` | Table 22's, `warned`, `asked` or `refused` |
   | `notes` | `[{page, sentence}]` | each page's interpretation reports: its repairs and marks that print otherwise |
   | `fallbacks` | `[{page, whole_page, rect, construct, row, pixels, bytes}]` | `rect` is `[x0, y0, x1, y1]` in points; `construct` the stable name, `row` section 3.5's words |
   | `lines` | `[string]` | the text report, whole |
   | `document`, `confinement`, `dry_run` | | the executable's, point 2 |

   `construct` is the `print_job::xps::Construct` variant's name in snake case (`blend_mode`). The
   enum is `#[non_exhaustive]` in another crate, so an explicit match here would need a wildcard
   that would mislabel a new row in silence; the derived name follows every row as it is added.
4. **The version changes when a key changes meaning or goes**; a key added is not a new version,
   so a reader ignores keys it does not know.

## Consequences

- No C accessor: section 4.1 names none, and `quorra_print_job_report` already hands a C caller the
  text. A `_report_json` reading `report_json` is one function when a host asks.
- `print-windows` depends on `serde_json`, already the workspace's.
