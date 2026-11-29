Status: complete
Given: 2026-11-29, in conversation — transcribed by the round
Owes: refuse incremental saves by name when an encrypted revision 2–4 file has no trailer /ID (pointing to whole-file rev-6 re-encryption via Protect instead of writing a corrupting or non-conforming /ID)

> Q1223: agreed

Reading:
Option 1. Refuse incremental saves by name into an encrypted revision 2, 3, or 4 file that lacks a trailer `/ID` (since its decryption key depends on an empty first identifier and no incremental update can both remain openable and meet Table 15's 16-byte `/ID` minimum). Keep the source file untouched and let hosts offer a whole-file "save a copy" freshly encrypted under revision 6 via `Protect`.
