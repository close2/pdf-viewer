# 4124 — An answer is read against its question, and a worker that answers another is ended

Session 2422. Status: **accepted**. Context: review 2385 findings W08 and W09.

`viewer-confined` decoded a worker's answer without the question it answered, so a reply of the
wrong variant was a well-formed answer; `quorra-confined`'s frame pull and focus query then let it
pass. `Confined::query` now checks the decoded `Reply` against the `Query` asked
(`answering::check`: one arm per question, no wildcard, so a question added to `viewer_core::Query`
stops the build until its reply is named). `Reply::None` answers every question but
`Query::TimerDue`, from the core's own dispatch: it is the answer when nothing is focused and
where a question names a page or place that is not showing, and `TimerDue` is answered over every
document. Any other mismatch is `ConfinedError::WrongAnswer { takes, answer }`, the worker is ended
through its canceller as for any broken contract, and `Resuming::after` stops rather than starting
another worker built from the same tree. The focus query now reports a failed query through the
window's `died` instead of dropping it.

W08's rule is the same one at the codec: a decoder accepts what its encoder writes and nothing
else. `pdf-vfs`'s four decoders ask that the reader is at its end (`WireError::Trailing`);
`pdf-transform`'s broker reads each request through `whole`, and a request kind with a payload it
does not take is `Stopped::Malformed`; `pdf-sandbox`'s raster reply takes an opacity flag of 0 or
1 and a colour tag of 0 to 4, with a profile under tag 3 alone.
