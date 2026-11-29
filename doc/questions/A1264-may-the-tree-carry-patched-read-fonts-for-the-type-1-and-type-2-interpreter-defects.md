Status: complete
Given: 2026-11-29, in conversation — transcribed by the round
Owes: draft the four upstream fontations/read-fonts bug reports (2345-T01, T02, T04, T08) with reproducers in doc/upstream/ for the owner to file, and refuse glyphs hitting those defects (drawing .notdef loudly) until an upstream release carries the fixes

> Q1264: agreed

Reading:
Option 1. Report all four `read-fonts` 0.44.0 charstring defects (2345-T01, T02, T04, T08) upstream to `fontations` with small reproducers (drafted in `doc/upstream/` for the owner to file), and until an upstream release fixes them, refuse glyphs whose charstrings hit those defects (drawing `.notdef` loudly rather than silently misdrawing outlines). Do not fork `read-fonts` and `skrifa` unless upstream stalls.
