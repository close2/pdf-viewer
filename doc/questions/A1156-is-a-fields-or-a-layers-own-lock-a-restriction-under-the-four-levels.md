Status: complete
Given: 2026-11-29, in conversation — transcribed by the round
Owes: route Table 227 bit 1 (field ReadOnly), Table 167 bit 7 (annotation ReadOnly), and Table 99 /Locked through pdf_model::restriction with all four reader levels, defaulting ReadOnly to on and /Locked (alongside the other restrictions) to off

> Q1156 your recommendation

Reading:
Option 3. Treat field `ReadOnly` (Table 227 bit 1), annotation `ReadOnly` (Table 167 bit 7), and layer `/Locked` (Table 99) as restrictions with all four user-overridable levels in `pdf_model::restriction` (removing the silent refusal on layers and the asymmetry with `LockedContents`), with `ReadOnly` defaulting to `on` so calculated or read-only form fields stay protected from accidental edits out of the box while remaining overridable when the user chooses, and `/Locked` (like the other restrictions) defaulting to `off`.
