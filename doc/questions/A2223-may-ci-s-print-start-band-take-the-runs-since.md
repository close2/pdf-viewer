Status: complete
Given: 2026-12-10, in conversation — transcribed by the round
Owes: update `doc/checks/print-start.toml`'s `github-windows-latest` row over the 14 warm starts (`profile` 0.32 .. 0.80, `created` 1.56 .. 3.68, `hello` 2.71 .. 6.36) and judge the median of the two warm starts rather than each individual start

> Q2153/Q2223: agreed

Reading: Option 3 with Option 1's band is chosen. Widen `github-windows-latest` over the 14 warm starts per ADR 5223 rule 3 and evaluate the median of the two warm starts so single-start shared-runner jitter does not fail merges while genuine slowdowns still fail.
