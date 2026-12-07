Status: complete
Given: 2026-12-07, in conversation — transcribed by the round
Owes: enable the `FlaglessAnnotations::MarkNothing` -> `Mechanical` match arm in `archive/decision.rs` (`answer_of`) so flagless annotations that make no visual mark (no `/AP`, border width 0 or `/C []`) receive `/F 4` (Print) automatically without requiring a profile, while keeping A448 unchanged for annotations that mark (ADR 4853)

> Q2079: good compromize. agreed

Reading: The recommendation is accepted: let `FlaglessAnnotations::MarkNothing` decide itself as `Mechanical`. Where every flagless annotation makes no visible mark (so adding `/F 4` changes nothing printed or shown), Print is written automatically without requiring a profile, allowing strict `refuse-any-loss` runs to convert those files while keeping A448 unchanged whenever any annotation makes a mark.
