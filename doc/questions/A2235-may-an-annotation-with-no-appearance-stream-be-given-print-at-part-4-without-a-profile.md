Status: complete
Given: 2026-12-10, in conversation — transcribed by the round
Owes: route `annotations/flags-entry-present` to `Mechanical` in `answer_of` at PDF/A-4 when no annotation touched by the rewrite has an appearance stream (`/AP`), per ISO 32000-2 Table 167 ("If the annotation does not contain any appearance streams this flag shall be ignored"), while keeping A448 unchanged at PDF/A-2 (ADR 6078)

> Q2235: agreed

Reading: Option 1 is chosen. At PDF/A-4 (ISO 32000-2), Table 167 explicitly states the Print flag is ignored when an annotation has no appearance stream, so writing `/F 4` changes nothing about what prints and can decide itself without a profile; at PDF/A-2 (ISO 32000-1 Table 165, which lacks that sentence), keep A448's refusal.
