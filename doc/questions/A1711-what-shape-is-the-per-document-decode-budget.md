Status: complete
Given: 2026-12-03, in conversation — transcribed by the round
Owes: add a per-document wasted-work decode budget counting bytes inflated by refused decodes (`TooLarge`, `Corrupt`) up to a few times `Limits::max_stream_len`, refusing further failing chains by name past it while never charging successful decodes (finding 2490-N06, composing with N05)

> Q1711: agreed

Reading: Option 1 is chosen: bound wasted work per document (bytes inflated by refused decodes — `TooLarge`/`Corrupt` — up to a few times `max_stream_len`), refusing further failing chains by name once exhausted. Successful decodes are never charged so large legitimate documents (e.g. scanned books) are unaffected.
