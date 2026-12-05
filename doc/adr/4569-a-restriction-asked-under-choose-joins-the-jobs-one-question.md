# 4569 — A restriction asked under `--choose` joins the job's one question

Session 2542. Status: **accepted**. Completes ADR 4542 for Table 22: a restriction at `ask` under
`--choose` refused before the dialog's question was put (record 2537's left item).

## Decision

1. Under `--choose` the job's `Command::Print(Printing::Start)` may meet `Event::Asking` — bit 3,
   and after a yes bit 12, at the reader's `ask` (`--restrictions` sets only those two; the
   default policy holds `/Enforce` at `warn`, so it never asks here). Each question's sentences
   are held, and the viewer is answered yes **for the interpretation only**: the pages must be
   read for paper before the job knows its losses, and the owner asked for one question.
2. ADR 4512's decision then runs with the held restrictions beside the losses: a job whose losses
   would print asks anyway, and a job whose losses ask asks once about both. The `TaskDialog` (or
   `MessageBoxW`) names each restriction first, `Restriction: <sentence>`, then each loss.
3. Yes prints, says each restriction and loss "as the reader answered", status 1. No — or a
   question that could not be put — spools nothing, and the status is 4 where the question named a
   restriction (RFC 0017 section 4.2's "refused by a restriction") and 5 where it named only losses.
4. A silent job still refuses at the first question, status 4 (ADR 4337 point 5).

## Why the provisional yes is not ADR 0814's "going ahead unasked"

`Event::Asking`'s contract is that nothing the question guards is done before a yes. What the
viewer's yes releases here is the print intent inside this process; what bit 3 guards is the
paper. No byte reaches the spooler, the dry-run file or `IPrintDocumentPackageTarget` before
`decide` has the reader's yes, and a no ends the run
with the job unsent. The alternative — two questions, the restriction's before the interpretation
and the losses' after — is the second window RFC 0017 §4.3 does not ask for.

## Cost

Bit 12's own `no`, which Table 22 makes "print, but degraded" (ADR 1203), has no button: the one
question is print or not, and its yes is a faithful print. `quorra-print` does not draw a degraded
job at all (a bit 12 refusal at `on` refuses the job, status 4), so nothing is printed that the
reader did not say yes to.

## Tests

`job::tests::a_restriction_at_ask_joins_the_question_under_choose_and_refuses_a_silent_job` (an
encrypted fixture with bit 3 clear: the dialog's job starts and holds one restriction; the silent
job is status 4), planted against the old refusal; `the_one_question_names_each_restriction_and_every_loss`.
