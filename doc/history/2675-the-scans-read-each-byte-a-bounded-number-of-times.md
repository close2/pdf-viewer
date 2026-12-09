# 2675 — The scans read each byte a bounded number of times, and the list counts what it was given

2026-12-09, `pdf-viewer-lane6` on branch `round-2675` (9f1acc10f, `main`). The audit lane: the
queue's Q007 and Q008 (reviews 2490 and 2491, read with 2498).

- **2490-N02** (ADR 5605). The rebuild scan and `damaged_dictionaries` read each `N G obj` candidate
  over its own stretch, up to the next header, and past it only from an allowance of one file
  length. A stream's data is cut over the whole file from one index of every `endstream`, as a view.
  Four `hostile_shapes` cases ran past ten seconds of processor time before; they take milliseconds
  now. A cross-reference test keeps an object whose string holds `2 0 obj`.
- **2490-N04** (ADR 5606). The embedded-file pass reads each offset once. It reads a stream only up
  to its `stream` keyword (`Parser::parse_indirect_object_short_of_data`). The fixture, 2^20 entries
  at one mebibyte stream with an indirect length under revision 5, ran past 10 s; now it takes 1.9 s.
- **2491-Q01, Q02, Q03** (ADR 5607). `DisplayList::commands_pushed` is a count that wrapping a run
  never lowers, and the budget charges from it; `put_back` restates without counting again. A show
  asks the bound every 64 glyphs. Each check asks the path under construction and the text clip as
  bytes about to be added. `ListBound::during` lowers the bound for a thread, never raises it. The
  tests read the bound's edge at 32 MiB with it. A divided read's share was not usable: a piece it
  stops declines the division.
- **Ledger**: no row edited. The clauses touched (Annex C.4, §7.6.2, §9.4.3, §8.5) keep their status.
  This change adds bounds, not readings.

**Gates.** `final.sh` over `-p pdf-syntax -p pdf-model -p pdf-render`: fmt 0, clippy `-D warnings`
0, pdf-sandbox bins 0, nextest 0 (4276 passed, 25 skipped; `audit-diff.py`: failed 0, expected 0),
rustdoc 0, fuzz check 0, conformance 0, corpus gate 0, on the second run. The first run's
conformance stage failed: four new defaults had no `// not a repair:` mark, and this paragraph was
missing. Its corpus stage had no release sandbox worker beside the release test binary, so
`final.sh` now builds one.

**Fail first.** N02 (4 cases) and N04 failed on `main`'s source. Q01, the Q02 path and Q03 failed
with the new mechanisms switched off. The Q02 text-clip case passes either way: it is a guard and
not a witness.

**Trap.** A divided read's share looks like a test seam for the list bound, but a piece the share
stops declines the division, and the page is read whole under the full bound.

**Left, in order.** (1) A Q02 text-clip fixture that fails first. (2) Q009: 2492-U03/U04,
2493-Y01/Y02. (3) The lexer still builds a literal string before `max_string_len` is checked (ADR 5605).
