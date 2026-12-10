Status: complete
Given: 2026-12-10, in conversation — transcribed by the round
Owes: keep `ROLE_MAP_NEEDS_A_JUDGEMENT` as the default refusal when PDF 2.0-only structure types appear at PDF/A-2 without `/RoleMapNS` or an operator `role-map`; provide a built-in opt-in automatic rolemap mitigation/preset (e.g. `H7+` -> `H6`, `Title` -> `H1`, `FENote` -> `Note`, `Em`/`Strong`/`Sub` -> `Span`, `Aside`/`DocumentFragment` -> `Div`, while still refusing `Artifact` or requiring explicit choice for it) so operators do not have to author all mappings manually

> Q2218: refuse and provide Automatic rolemap as mitigation (does this make sense? have I understood the problem correctly?)

Reading: Option (a) by default, paired with an explicit opt-in automatic rolemap preset as mitigation. By default, continue refusing with `ROLE_MAP_NEEDS_A_JUDGEMENT` rather than silently guessing semantic mappings (`Title` -> `H1`, `Em` -> `Span`, etc.); offer the standard PDF-2.0-to-PDF-1.x rolemap as an opt-in mitigation/preset for operators who accept that flattening.
