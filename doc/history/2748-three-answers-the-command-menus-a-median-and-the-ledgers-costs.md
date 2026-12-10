# 2748 — Three answers: the command menus hidden, a median judged, the ledger's costs to their ADRs

2026-12-10, `pdf-viewer-lane7`, `round-2748` on main `ca65efe7b`; ADRs 6189 to 6191.

- **A2234** (§12.2, Table 147's `/HideMenubar`; ADR 6189). `quorra-gtk` hides its command
  `GtkPopoverMenuBar` (`Ui::commands`) and `quorra-qt` each command `QMenu`'s action when a document
  asks; the levels' menu stays in both, and `NOT_THE_DOCUMENTS_TO_HIDE` says what was hidden and what
  was kept. Tests: `viewer-gtk`'s `chrome_tests` under `xvfb-run -a`, and a new C++ entry
  `menu_bar_shown` read by `viewer-qt`'s `window_checks` on Qt's offscreen platform.
- **A2223** (ADR 6190). `doc/checks/print-start.toml`'s `github-windows-latest` row retaken over
  Q2223's fourteen warm starts (profile 0.32 .. 0.80, created 1.56 .. 3.68, hello 2.71 .. 6.36), and
  `start_band` judges `confined::band::median` of the starts, figure by figure, printing each start
  unjudged. A unit test holds one start inside and one outside passing by the median.
- **A2215** (ADR 5861 point 4, ADR 6191). A census of every note found about sixty measured costs
  in twenty-five rows, not Q2215's eight; each sentence now keeps its claim and cites the ADR that
  holds the figure and the example that measures it again. Four figures no ADR held are recorded in
  ADR 6191 (two of them disagreed with the ADR the note cited). Memory peaks are left: a note mixes
  them with budgets the code sets, and A2215 decided instructions and clocks.
  `ledger_notes::no_ledger_note_states_a_measured_cost` holds the count at zero.
- **Premises.** Q2234's "a few lines per window" held. Q2215's list was short by seventeen rows,
  among them §12.5.3's clone time, which the census missed and the gate found.
- **Ledger**: §12.2 `departed` before and after, its note narrowed to the levels' menu and GTK's
  `/CenterWindow`; the twenty-five cost rows keep their statuses.
- **Owner audit files not edited.**

**Gates.** `final.sh` (`-p viewer-host -p viewer-gtk -p viewer-qt -p print-windows -p conformance`,
with the Windows lint and the audit difference added). First run: fmt 0, bins 0, audit 0; clippy
101 (unchecked arithmetic in the new scanner), rustdoc and the Windows lint 101 on a full disk (os
error 28), conformance 101 on an escaped quote that broke the ledger's TOML. Second run: clippy and
the lint 101 on `median`'s arithmetic, nextest 1 failure (this paragraph's first form). Third run, on the final source: fmt 0, clippy 0,
bins 0, nextest 0 (1475 passed), rustdoc 0, audit difference 0 against 0, Windows lint 0,
conformance 0 (533 passed); this paragraph's figures were written after it.

**Left**: memory peaks in notes, if the owner wants them under ADR 5861 too.
