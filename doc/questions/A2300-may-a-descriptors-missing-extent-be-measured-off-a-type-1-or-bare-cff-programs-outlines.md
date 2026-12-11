Status: complete
Given: 2026-12-11, in conversation — transcribed by the round
Owes: none — keep ADR 6494 (`font/descriptor-extent-unstated` stays refused for Type 1 and bare CFF programs missing `/Ascent` or `/Descent`); reopen only if a real file hits it (weighing option 4, `/FontBBox` bottom for `/Descent`, first)

> Q2300: agreed

Reading: Option 1 is chosen. Since zero files in the 603-file corpus are stopped by this class and `/Ascent` cannot be reliably inferred from bare outlines, keep refusing `font/descriptor-extent-unstated` and revisit only if a real document hits it.
