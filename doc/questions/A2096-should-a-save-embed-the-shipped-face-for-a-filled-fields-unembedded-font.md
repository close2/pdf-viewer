Status: complete
Given: 2026-12-08, in conversation — transcribed by the round
Owes: none — built by ADR 5117 (the construction in `pdf_font::shipped_program`) and ADR 5118 (the save embeds it and keeps the claim)

> Q2096: agreed

Reading: Option 2 is chosen: embed the shipped face as that font's program in the appearance's own resources (matching A47's construction for PDF/A) so filling a form field with an unembedded `/DA` font preserves the document's PDF/UA claim rather than stripping it.
