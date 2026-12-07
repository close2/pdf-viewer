Status: complete
Given: 2026-12-07, in conversation — transcribed by the round
Owes: none — keep ADR 4774 as built (restate `/Version` as `1.7` on PDF/A-2 output and drop the PDF/UA-2 claim by name; preserving PDF/UA-2 belongs on PDF/A-4 with `%PDF-2.0`)

> Q2069: agreed

Reading: Option 1 is chosen: keep ADR 4774. A PDF/A-2 output conforms to ISO 32000-1 (`1.7`), while PDF/UA-2 requires PDF 2.0, so writing `%PDF-1.7` alongside `/Version /2.0` would make contradictory base-version claims in one file. Restate `/Version` as `1.7` and drop the PDF/UA-2 claim by name; PDF/A-4 (`%PDF-2.0`) is the route when preserving PDF/UA-2.
