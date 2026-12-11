Status: complete
Given: 2026-12-11, in conversation — transcribed by the round
Owes: change `unmapped` default at both ISO 19005-4 section 6.1.3 rows from `stop` to `carry` (under `https://github.com/close2/quorra/ns/document-information/1.0/` per A779) for runs with no profile, keeping `discard` on `as-shown`, `as-if-printed`, and `only-metadata-loss`, and keeping existing refusals where a value cannot be carried as stated (ADR 6253)

> Q2257 agreed, why wouldn't we? what's the downside?

Reading: Option 1 is chosen. Carry unmapped custom document-information keys by default at PDF/A-4 under `https://github.com/close2/quorra/ns/document-information/1.0/` (losing no data and letting 27 real sources convert without a profile), while `as-shown`, `as-if-printed`, and `only-metadata-loss` keep `discard`.
