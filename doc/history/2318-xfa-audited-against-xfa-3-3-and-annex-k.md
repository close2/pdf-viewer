# 2318 — XFA's static half and the new merge, audited against XFA 3.3 and Annex K

Worked in the `round-2318` worktree. A read-only round on main at `6485f55b4` that built nothing.
It read the code answering ISO 32000-2 Annex K and XFA 3.3: the resource reader, the static half's
binding, writer, validations, events and pictures, round 2304's merge, and the XML reader's
budgets. The review is `doc/reviews/2318-xfa-audit.md`, and its findings are in
`doc/reviews/2318-xfa-audit/findings.json`: 18 findings, none high, 8 medium and 10 low.

- **The most serious** are X01 and X16, work bounded by no budget. The merge's per-instance data
  search is quadratic in the records. The picture walk is combinatorial in a date clause's `*`s
  and recursive per fraction digit of a numeric `8`, with the value unbounded. X02:
  `MAX_PACKET_BYTES` is checked after a decode of up to 1 GiB.
- **Readings** (X03, X04, X05, X13): the static half's record and global data contradict pages 531
  and 176, and the merge reads them differently. A pageArea's `occur` takes subform defaults and
  makes a static form "dynamic", which turns the save's data writing off. The merge declines
  nothing for `mergeMode`, a config's records or further records. `prePrint` validation is unread.
- **The writer** (X07, X10): a character XML cannot hold is written raw into `datasets`, and a
  form with no `datasets` packet gains none.
- **`occur`'s defaults**: no erratum and no later text exist. The pdf-issues set holds four XFA
  issues, none on `occur`, and XFA 3.3 is the last edition. ADR 3917's reading stands, and page
  338's own example drops its optional section under it (X12).

Three Sonnet subagents did mechanical work: a census of the pdf.js corpus's XFA packets (six forms;
none reaches X03, X04, X07 or X08), a picture-clause comparison, and a validate/event comparison.
Every item that became a finding was re-read here. The items not taken are listed in the review.
No owner question was needed.

**Gates.** None ran. The brief made this round read-only, with no `cargo` command of any kind,
because disk is the machine's limit and the lane has no build directory. The round changed
documentation only. No gate ran (0 of 0).
