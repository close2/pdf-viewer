Status: complete
Given: 2026-12-05, in conversation — transcribed by the round
Owes: none — keep ADR 4551 as built (`print-job` states `fsType = 0x0008` Editable embedding, obfuscated per ECMA-388 `[M2.46]–[M2.47]`, on rebuilt CFF OpenType fonts)

> q1940: agreed

Reading: Option 1 is chosen. Keep Editable embedding (`0x0008`, obfuscated per ECMA-388) on temporary fonts rebuilt by `print-job`: Preview & Print (`0x0004`) already permits printing, the rebuilt font exists only for this job, and stating `0x0008` avoids Windows's CFF-outlining bug so printed PDFs preserve selectable text.
