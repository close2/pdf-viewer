Status: complete
Given: 2026-12-08, in conversation — transcribed by the round
Owes: implement option 2 — move/share the shipped-face embedding construction from `pdf-transform` into `pdf-font` or `pdf-model` and embed the shipped face (with matching Helvetica metrics for the standard fourteen) in the filled field appearance's resources when `/DA` names an unembedded font, preserving the document's PDF/UA claim (ADR 4989, A47)

> Q2096: agreed

Reading: Option 2 is chosen: embed the shipped face as that font's program in the appearance's own resources (matching A47's construction for PDF/A) so filling a form field with an unembedded `/DA` font preserves the document's PDF/UA claim rather than stripping it.
