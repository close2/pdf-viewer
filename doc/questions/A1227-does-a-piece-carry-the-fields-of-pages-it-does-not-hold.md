Status: complete
Given: 2026-11-29, in conversation — transcribed by the round
Owes: prune /AcroForm fields in split, merge, and pages unless at least one widget sits on a carried page (preserving non-terminal ancestors, filtering /CO to match, running collision checks over kept fields, and listing every pruned field in the report)

> Q1227: agreed

Reading:
Option 1. In `split`, `merge`, and `pages`, prune `/AcroForm` fields whose widgets all belong to uncarried pages (retaining only fields with at least one widget on a carried page plus their non-terminal ancestors), filter `/CO` to match, run field-collision checks over the kept fields, and name every pruned field in the report so unselected pages' form values are never silently carried into output pieces.
