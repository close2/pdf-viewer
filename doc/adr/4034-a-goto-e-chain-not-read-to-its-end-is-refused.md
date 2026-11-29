# 4034 — A GoToE chain not read to its end is refused

Session 2382. Status: **accepted**. Context: review 2378 finding A05; ISO 32000-2 §12.6.4.4
Table 205.

`embedded_go_to` stopped at a `/T` step with no `/R`, an `/R` other than `P` or `C`, or the 32nd
step, and kept the path read so far, so the action landed in an intermediate document and resolved
`/D` there. Table 205 makes `/R` required with exactly those two values. Each of the three is now
`Action::Refused` with its own sentence, as a `/R /C` step naming no child is.

That `/R /C` arm used `refused(b"GoToE")`, which answers only for Table 201's three declined types
and so returned `None`: the action vanished rather than being refused. It now has its sentence too.

Test: `action::tests::a_target_chain_cut_short_is_refused`.
