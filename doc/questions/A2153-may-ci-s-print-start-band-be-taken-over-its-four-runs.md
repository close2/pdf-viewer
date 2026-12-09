Status: complete
Given: 2026-12-09, in conversation — transcribed by the round
Owes: recompute `doc/checks/print-start.toml`'s `github-windows-latest` row using ADR 5223 rule 3 over the eight warm starts of the four clean runs (`48170096597`, `48196934793`, `48267884990`, `48288009995`), widening both ends, and merge the Windows print stack once CI is green

> q2153: agreed

Reading: Option 1 is chosen. Recompute `github-windows-latest` in `doc/checks/print-start.toml` per ADR 5223 rule 3 across the eight warm starts of the four clean runs so both ends reflect the actual GitHub runner pool spread, unblocking the Windows print stack.
