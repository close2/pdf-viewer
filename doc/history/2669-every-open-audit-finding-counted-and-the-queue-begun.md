# 2669 — Every open audit finding counted, and the queue begun

2026-12-09, `pdf-viewer-lane6` on branch `round-2669` (c7184748d), the audit lane's first round.

- **The inventory**: every finding of every audit and review under `doc/reviews/` (1 636 in
  `findings.json`, plus the `fixes.md` queues of reviews 1983 and 2038) decided fixed / argued /
  owner / open from the tree — records, ADRs, `git log --grep`, the orchestrator's carry notes and
  the named code — by seven Sonnet readers over disjoint batches, merged and checked for every id.
  1983, 2038 and the clause audits 2128–2282 are answered whole; review 2194 keeps T04 and T05; the
  reviews from 2307 on hold the open ones. The queue, highest severity first and grouped into
  rounds, is the orchestrator's audit queue, not a file of the tree, because it changes every
  round; a row marked `open?` was read lightly and its round checks the premise first.
- **Fixed from the top** (each test failed on the unfixed source, by assertion):
  - 2321-W02 (ADR 5557): text on a layer that is off *is* in the text layer — §8.11.3.1 hides marks,
    not codes, and the redaction counts this layer against its own walk, so it must be. The walk and
    `Interpretation::text_layer`'s doc said the opposite and are corrected; two tests pin both halves,
    one of them a redaction removing hidden text (it did; nothing held it). Selection of hidden text
    is queued as 2669-F01.
  - 2368-X01 (ADR 5558): the readback's word-gap cursor is `Tm × CTM` on the page, so runs placed by
    `cm`, a form's matrix or an annotation's rectangle no longer glue (`HelloWorld`, `JohnSmith`).
  - 2365-B01: `doc/state-of-play.md` names no owner direction; conformance
    `navigational_direction::state_of_play_states_no_direction` holds it.
  - 2372-R01 (ADR 5559): the Qt print loop places each page by its own `PrintSize`
    (`Host::print_page_cell`) and states its sheet first; a landscape page is no longer stretched.
  - 2379-N01 (ADR 5560): a retyping removes the producer's `/RC`; `/DS` stays, as the style drawn.
  - 2490-N03 (ADR 5561): an object stream's stated end by binary search; a repeated offset is an
    object lost to damage, not a second parse.
- **Left in order**: the queue's head — 2307-S01 (confined default, A1128, several rounds), the
  2325 accessibility four, 2327-H05, 2364-D06, the 2375 form-interaction four, 2396-I01, 2490-N02
  and N04 (N04 wants an encrypted fixture with a parse counter), 2491-Q01–Q03.
- No owner audit file edited; no ledger status moved (§7.5.7, §7.7.3.3, §8.11.3.1, §9.4.4,
  §12.5.6.2, §12.5.6.6 stay `implemented`, their notes still true).

**Gates.** fmt 0; clippy 0 (`-p pdf-syntax -p pdf-model -p pdf-transform -p viewer-core -p
viewer-qt --all-targets -D warnings`); bins 0; nextest 6466 of 6474 passed, the 8 failures
`viewer-qt` media tests whose `pdf-media-worker` the gate had not built (trap 10), 8 of 8 passed
once built; Windows lint 0; rustdoc 0; conformance passed once this record stated its gates.

- Habit: `pkill -f <pattern>` from the round's own shell matches that shell's command line and
  kills it (exit 144); stop a job by the pid `tools/wait.sh --start` printed.
