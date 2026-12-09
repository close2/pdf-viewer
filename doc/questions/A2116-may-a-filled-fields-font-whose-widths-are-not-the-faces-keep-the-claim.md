Status: complete
Given: 2026-12-09, in conversation — transcribed by the round
Owes: move/share ADR 2262's width-fitting construction from `pdf-transform` to `pdf-font` and embed a width-fitted copy of the shipped face renamed as this program's own font (preserving the font licence) when a filled PDF/UA field's unembedded `/DA` font states custom `/Widths`, keeping the PDF/UA claim (ADR 5149)

> Q2116: agreed

Reading: Option 3 is chosen. Embed a copy of the shipped face fitted to the producer's `/Widths` (renamed as this program's own font so the unmodified face name is not misused under its licence), preserving both what the window displayed and the document's PDF/UA claim.
